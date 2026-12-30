#include "chip.h"

#include <cerrno>
#include <ctime>

#include "Arduino.h"
#include "WiFi.h"
#include "check.h"
#include "esp_adc/adc_oneshot.h"
#include "esp_app_desc.h"
#include "esp_chip_info.h"
#include "esp_core_dump.h"
#include "esp_heap_caps.h"
#include "esp_mac.h"
#include "esp_netif.h"
#include "esp_random.h"
#include "lwip/dns.h"
#include "lwip/sockets.h"
#include "mbedtls/ecdsa.h"
#include "mbedtls/sha256.h"
#include "mbedtls/ssl.h"
#include "nvs.h"

FakeEsp32 chip;
FakeSerial Serial;
WiFiClass WiFi;

namespace {

const esp_partition_t kSlots[2] = {
    {nullptr, 0, 0x10, 0x10000, 0x140000, 4096, "app0", false, false},
    {nullptr, 0, 0x11, 0x150000, 0x140000, 4096, "app1", false, false},
};
dns_found_callback waitingAnswer = nullptr;
void* waitingArgument = nullptr;
esp_timer_cb_t timerFunction = nullptr;
bool isInTcpTask = false;

}  // namespace

// --- Arduino

uint32_t millis() { return chip.tick; }
void delay(uint32_t milliseconds) { chip.tick += milliseconds; }
void pinMode(uint8_t pin, uint8_t mode) { chip.isInput[pin] = (mode & INPUT) != 0; }
void digitalWrite(uint8_t pin, uint8_t level) { chip.levels[pin] = level; }
int digitalRead(uint8_t pin) { return chip.levels[pin]; }
uint32_t analogReadMilliVolts(uint8_t pin) { return static_cast<uint32_t>(chip.millivolts[pin]); }
extern "C" void configTime(long, int, const char*, const char*, const char*) {}

void WiFiClass::persistent(bool persistent) { chip.wifi.push_back(persistent ? "keep" : "do not keep"); }
bool WiFiClass::mode(wifi_mode_t mode) {
  chip.wifi.push_back(mode == WIFI_STA ? "station" : "other");
  return true;
}
bool WiFiClass::setAutoReconnect(bool) { return true; }
wl_status_t WiFiClass::begin(const char* ssid, const char* passphrase, int32_t, const uint8_t*, bool) {
  chip.wifi.push_back(std::string("begin ") + ssid + " " + passphrase);
  return WL_DISCONNECTED;
}
bool WiFiClass::reconnect() {
  chip.wifi.push_back("again");
  return true;
}
int8_t WiFiClass::RSSI() { return chip.hasAddress ? -61 : 0; }

extern "C" {

// --- Pins

esp_err_t gpio_get_io_config(gpio_num_t number, gpio_io_config_t* out) {
  out->ie = chip.isInput[number];
  return ESP_OK;
}
int gpio_get_level(gpio_num_t number) { return chip.isInput[number] ? chip.levels[number] : 0; }

esp_err_t adc_oneshot_io_to_channel(int pin, adc_unit_t* const unit, adc_channel_t* const channel) {
  *channel = ADC_CHANNEL_6;
  *unit = pin >= 32 ? ADC_UNIT_1 : ADC_UNIT_2;
  return pin == 34 || pin == 25 ? ESP_OK : ESP_ERR_NOT_FOUND;
}

// --- The chip

const esp_app_desc_t* esp_app_get_description(void) {
  static esp_app_desc_t description = {};
  memcpy(description.project_name, "dolum", 6);
  memcpy(description.version, "1.4.0", 6);
  memset(description.app_elf_sha256, 0xAB, 32);
  return &description;
}
void esp_chip_info(esp_chip_info_t* out) { out->revision = 301; }
esp_err_t esp_core_dump_image_check(void) { return ESP_OK; }
size_t heap_caps_get_free_size(uint32_t) { return 200000; }
size_t heap_caps_get_minimum_free_size(uint32_t) { return 150000; }
size_t heap_caps_get_largest_free_block(uint32_t) { return 110000; }
esp_err_t esp_read_mac(uint8_t* mac, esp_mac_type_t) {
  const uint8_t kMac[6] = {0x34, 0x85, 0x18, 0x00, 0x11, 0x22};
  memcpy(mac, kMac, 6);
  return ESP_OK;
}
void esp_fill_random(void* out, size_t size) { memset(out, 0x5A, size); }
void esp_restart(void) { ++chip.restarts; }
esp_reset_reason_t esp_reset_reason(void) { return ESP_RST_BROWNOUT; }

esp_err_t esp_task_wdt_init(const esp_task_wdt_config_t*) { return ESP_ERR_INVALID_STATE; }
esp_err_t esp_task_wdt_reconfigure(const esp_task_wdt_config_t* config) {
  CHECK(config->trigger_panic);
  chip.watchdogTime = config->timeout_ms;
  return ESP_OK;
}
esp_err_t esp_task_wdt_add_user(const char*, esp_task_wdt_user_handle_t* out) {
  *out = reinterpret_cast<esp_task_wdt_user_handle_t>(&chip);
  return ESP_OK;
}
esp_err_t esp_task_wdt_reset_user(esp_task_wdt_user_handle_t) {
  ++chip.watchdogMeals;
  return ESP_OK;
}

esp_err_t esp_timer_create(const esp_timer_create_args_t* settings, esp_timer_handle_t* out) {
  timerFunction = settings->callback;
  *out = reinterpret_cast<esp_timer_handle_t>(&timerFunction);
  return ESP_OK;
}
esp_err_t esp_timer_start_once(esp_timer_handle_t, uint64_t time) {
  chip.timerTime = time;
  return ESP_OK;
}
esp_err_t esp_timer_stop(esp_timer_handle_t) {
  chip.timerTime = 0;
  return ESP_OK;
}

// --- Program slots

const esp_partition_t* esp_ota_get_running_partition(void) { return &kSlots[0]; }
const esp_partition_t* esp_ota_get_next_update_partition(const esp_partition_t*) {
  return &kSlots[chip.hasSecondSlot ? 1 : 0];
}
esp_err_t esp_ota_begin(const esp_partition_t* slot, size_t size, esp_ota_handle_t* out) {
  CHECK(slot == &kSlots[1]);
  chip.isErasedAtOnce = size != OTA_WITH_SEQUENTIAL_WRITES;
  chip.slot.clear();
  *out = 7;
  ++chip.openUpdates;
  return ESP_OK;
}
esp_err_t esp_ota_write(esp_ota_handle_t handle, const void* bytes, size_t size) {
  CHECK(handle == 7 && chip.openUpdates == 1);
  chip.slot.append(static_cast<const char*>(bytes), size);
  return ESP_OK;
}
esp_err_t esp_ota_end(esp_ota_handle_t) {
  --chip.openUpdates;
  return chip.isImageRight ? ESP_OK : ESP_FAIL;
}
esp_err_t esp_ota_abort(esp_ota_handle_t) {
  --chip.openUpdates;
  return ESP_OK;
}
esp_err_t esp_ota_set_boot_partition(const esp_partition_t*) {
  ++chip.bootSelections;
  return ESP_OK;
}
esp_err_t esp_ota_mark_app_valid_cancel_rollback(void) {
  ++chip.confirmations;
  return ESP_OK;
}
esp_err_t esp_ota_mark_app_invalid_rollback_and_reboot(void) {
  ++chip.returns;
  return ESP_FAIL;
}
esp_err_t esp_ota_get_state_partition(const esp_partition_t*, esp_ota_img_states_t* out) {
  *out = chip.state;
  return ESP_OK;
}

// --- Store

esp_err_t nvs_open(const char* name, nvs_open_mode_t mode, nvs_handle_t* out) {
  CHECK(strlen(name) <= 15);
  *out = 1;
  if (chip.storeError) return chip.storeError;
  return mode == NVS_READONLY && chip.store.empty() ? ESP_ERR_NVS_NOT_FOUND : ESP_OK;
}
esp_err_t nvs_get_blob(nvs_handle_t, const char* key, void* out, size_t* size) {
  const auto found = chip.store.find(key);
  if (found == chip.store.end()) return ESP_ERR_NVS_NOT_FOUND;
  if (found->second.size() > *size) return ESP_ERR_NVS_INVALID_LENGTH;
  *size = found->second.size();
  memcpy(out, found->second.data(), *size);
  return ESP_OK;
}
esp_err_t nvs_set_blob(nvs_handle_t, const char* key, const void* bytes, size_t size) {
  chip.store[key] = std::string(static_cast<const char*>(bytes), size);
  return ESP_OK;
}
esp_err_t nvs_commit(nvs_handle_t) { return ESP_OK; }
void nvs_close(nvs_handle_t) {}

// --- Network

esp_netif_t* esp_netif_get_default_netif(void) { return reinterpret_cast<esp_netif_t*>(&chip); }
bool esp_netif_is_netif_up(esp_netif_t*) { return true; }
esp_err_t esp_netif_get_ip_info(esp_netif_t*, esp_netif_ip_info_t* out) {
  *out = {};
  if (chip.hasAddress) out->ip.addr = 0x3300A8C0;  // 192.168.0.51
  return ESP_OK;
}
esp_err_t esp_netif_tcpip_exec(esp_netif_callback_fn function, void* context) {
  isInTcpTask = true;
  const esp_err_t result = function(context);
  isInTcpTask = false;
  return result;
}

err_t dns_gethostbyname_addrtype(const char* name, ip_addr_t* out, dns_found_callback found, void* argument,
                                 uint8_t) {
  CHECK(isInTcpTask);
  if (name[0] >= '0' && name[0] <= '9') {
    out->u_addr.ip4.addr = chip.server.address;
    return ERR_OK;
  }
  if (!chip.isAnswerLate) return ERR_VAL;
  CHECK(!waitingAnswer);
  waitingAnswer = found;
  waitingArgument = argument;
  return ERR_INPROGRESS;
}

int lwip_socket(int, int, int) { return 54; }
int lwip_connect(int, const struct sockaddr* name, socklen_t) {
  CHECK(reinterpret_cast<const sockaddr_in*>(name)->sin_addr.s_addr == chip.server.address);
  if (chip.server.isListening) chip.server.connect();
  errno = EINPROGRESS;
  return -1;
}
int lwip_fcntl(int, int command, int value) {
  CHECK(command == F_SETFL && value == O_NONBLOCK);
  return 0;
}
int lwip_setsockopt(int, int, int, const void*, socklen_t) { return 0; }
int lwip_getsockopt(int, int, int, void* out, socklen_t*) {
  *static_cast<int*>(out) = chip.server.isListening ? 0 : 111;
  return 0;
}
int lwip_select(int, fd_set*, fd_set*, fd_set*, struct timeval* time) {
  CHECK(time && time->tv_sec == 0 && time->tv_usec == 0);
  return 1;
}
ssize_t lwip_send(int, const void* bytes, size_t size, int flags) {
  CHECK(flags == MSG_DONTWAIT);
  chip.server.take(static_cast<const uint8_t*>(bytes), size);
  return static_cast<ssize_t>(size);
}
ssize_t lwip_recv(int, void* out, size_t capacity, int flags) {
  CHECK(flags == MSG_DONTWAIT);
  const size_t size = chip.server.give(static_cast<uint8_t*>(out), capacity);
  if (size > 0 || chip.server.endsThen) return static_cast<ssize_t>(size);
  errno = EAGAIN;
  return -1;
}
int lwip_close(int) { return 0; }

// --- mbedTLS

void mbedtls_sha256_init(mbedtls_sha256_context* ctx) { ctx->state = nullptr; }
void mbedtls_sha256_free(mbedtls_sha256_context* ctx) {
  delete static_cast<Sha256*>(ctx->state);
  ctx->state = nullptr;
}
int mbedtls_sha256_starts(mbedtls_sha256_context* ctx, int is224) {
  CHECK(!ctx->state && !is224);
  auto* hash = new Sha256;
  hash->begin();
  ctx->state = hash;
  return 0;
}
int mbedtls_sha256_update(mbedtls_sha256_context* ctx, const unsigned char* bytes, size_t size) {
  static_cast<Sha256*>(ctx->state)->add(bytes, size);
  return 0;
}
int mbedtls_sha256_finish(mbedtls_sha256_context* ctx, unsigned char* out) {
  static_cast<Sha256*>(ctx->state)->end(out);
  return 0;
}
int mbedtls_sha256(const unsigned char* bytes, size_t size, unsigned char* out, int) {
  Sha256 hash;
  hash.begin();
  hash.add(bytes, size);
  hash.end(out);
  return 0;
}

void mbedtls_mpi_init(mbedtls_mpi*) {}
void mbedtls_mpi_free(mbedtls_mpi*) {}
int mbedtls_mpi_read_binary(mbedtls_mpi* number, const unsigned char* bytes, size_t size) {
  CHECK(size == 32);
  memcpy(number->bytes, bytes, 32);
  return 0;
}
void mbedtls_ecp_point_init(mbedtls_ecp_point*) {}
void mbedtls_ecp_point_free(mbedtls_ecp_point*) {}
void mbedtls_ecp_group_init(mbedtls_ecp_group* group) { group->id = 0; }
void mbedtls_ecp_group_free(mbedtls_ecp_group*) {}
int mbedtls_ecp_group_load(mbedtls_ecp_group* group, mbedtls_ecp_group_id id) {
  group->id = id;
  return 0;
}
int mbedtls_ecp_point_read_binary(const mbedtls_ecp_group* group, mbedtls_ecp_point* point,
                                  const unsigned char* bytes, size_t size) {
  CHECK(group->id == MBEDTLS_ECP_DP_SECP256R1 && size == 65);
  memcpy(point->bytes, bytes, 65);
  return bytes[0] == 4 ? 0 : -1;
}
int mbedtls_ecp_check_pubkey(const mbedtls_ecp_group*, const mbedtls_ecp_point*) { return 0; }
int mbedtls_ecdsa_verify(mbedtls_ecp_group*, const unsigned char* hash, size_t, const mbedtls_ecp_point* point,
                         const mbedtls_mpi* r, const mbedtls_mpi* s) {
  unsigned char signature[64];
  memcpy(signature, r->bytes, 32);
  memcpy(signature + 32, s->bytes, 32);
  return verifyP256(point->bytes, hash, signature) ? 0 : -1;
}

void mbedtls_ssl_init(mbedtls_ssl_context* ssl) { *ssl = {}; }
void mbedtls_ssl_free(mbedtls_ssl_context* ssl) { *ssl = {}; }
void mbedtls_ssl_config_init(mbedtls_ssl_config* conf) { *conf = {}; }
void mbedtls_ssl_config_free(mbedtls_ssl_config* conf) { *conf = {}; }
int mbedtls_ssl_config_defaults(mbedtls_ssl_config*, int, int, int) { return 0; }
void mbedtls_ssl_conf_rng(mbedtls_ssl_config* conf, int (*f)(void*, unsigned char*, size_t), void*) {
  conf->random = f;
}
void mbedtls_ssl_conf_authmode(mbedtls_ssl_config* conf, int mode) { conf->mode = mode; }
void mbedtls_ssl_conf_verify(mbedtls_ssl_config* conf, int (*f)(void*, mbedtls_x509_crt*, int, uint32_t*),
                             void* context) {
  conf->verify = f;
  conf->verifyContext = context;
}
int mbedtls_ssl_setup(mbedtls_ssl_context* ssl, const mbedtls_ssl_config* conf) {
  ssl->conf = conf;
  return 0;
}
int mbedtls_ssl_set_hostname(mbedtls_ssl_context* ssl, const char* name) {
  ssl->isNameSet = true;
  chip.server.nameInTls = name ? name : "";
  return 0;
}
void mbedtls_ssl_set_bio(mbedtls_ssl_context* ssl, void* bio, mbedtls_ssl_send_t* send,
                         mbedtls_ssl_recv_t* receive, mbedtls_ssl_recv_timeout_t*) {
  ssl->bio = bio;
  ssl->send = send;
  ssl->receive = receive;
}
// As mbedtls_ssl_read_record() does with warnings: on and on inside one call.
static int swallow(mbedtls_ssl_context* ssl) {
  unsigned char record[7];
  int got = 0;
  do {
    got = ssl->receive(ssl->bio, record, sizeof record);
  } while (got > 0);
  return got;
}
// Shows a chain of two certificates, the upper one first, as mbedTLS does.
int mbedtls_ssl_handshake(mbedtls_ssl_context* ssl) {
  const mbedtls_ssl_config& conf = *ssl->conf;
  CHECK(ssl->isNameSet && conf.random && conf.verify);
  CHECK(conf.lowest == MBEDTLS_SSL_VERSION_TLS1_2 && conf.highest == MBEDTLS_SSL_VERSION_TLS1_2);
  if (chip.isNoisy) return swallow(ssl);
  if (++chip.handshakeSteps % 2 == 1) return MBEDTLS_ERR_SSL_WANT_READ;
  std::string bytes = "certificate of the authority";
  mbedtls_x509_crt shown = {};
  uint32_t flags = 8;
  for (int depth = 1; depth >= 0; --depth) {
    if (depth == 0) bytes = chip.server.certificate;
    shown.raw.p = reinterpret_cast<unsigned char*>(&bytes[0]);
    shown.raw.len = bytes.size();
    const int result = conf.verify(conf.verifyContext, &shown, depth, &flags);
    if (result != 0) return result;
  }
  return 0;
}
int mbedtls_ssl_read(mbedtls_ssl_context* ssl, unsigned char* out, size_t capacity) {
  if (chip.isNoisy) return swallow(ssl);
  return ssl->receive(ssl->bio, out, capacity);
}
int mbedtls_ssl_write(mbedtls_ssl_context* ssl, const unsigned char* bytes, size_t size) {
  return ssl->send(ssl->bio, bytes, size);
}
int mbedtls_ssl_close_notify(mbedtls_ssl_context*) { return 0; }

}  // extern "C"

void mbedtls_ssl_conf_min_tls_version(mbedtls_ssl_config* conf, mbedtls_ssl_protocol_version version) {
  conf->lowest = version;
}
void mbedtls_ssl_conf_max_tls_version(mbedtls_ssl_config* conf, mbedtls_ssl_protocol_version version) {
  conf->highest = version;
}

void answerNames() {
  ip_addr_t address = {};
  address.u_addr.ip4.addr = chip.server.address;
  const dns_found_callback answer = waitingAnswer;
  waitingAnswer = nullptr;
  if (answer) answer("", chip.server.isNameKnown ? &address : nullptr, waitingArgument);
}
