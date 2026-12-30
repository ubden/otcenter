#if defined(ESP32)

#include <Arduino.h>
#include <WiFi.h>

#include <cstring>
#include <ctime>
#include <string_view>

#include <driver/gpio.h>
#include <esp_adc/adc_oneshot.h>
#include <esp_app_desc.h>
#include <esp_arduino_version.h>
#include <esp_chip_info.h>
#include <esp_core_dump.h>
#include <esp_heap_caps.h>
#include <esp_mac.h>
#include <esp_netif.h>
#include <esp_ota_ops.h>
#include <esp_random.h>
#include <esp_system.h>
#include <esp_task_wdt.h>
#include <esp_timer.h>
#include <mbedtls/ecdsa.h>
#include <mbedtls/sha256.h>
#include <nvs.h>

#include "../otc/chip.h"
#include "../otc/network_board.h"
#include "../otc/text.h"
#include "connection.h"

#if ESP_ARDUINO_VERSION < ESP_ARDUINO_VERSION_VAL(3, 3, 0) || ESP_ARDUINO_VERSION_MAJOR > 3
#error "OTCenterNode was written for the ESP32 Arduino core 3.3.x"
#endif

namespace otc::chip {

namespace {

constexpr uint32_t kWatchdogTime = 30000;
// The trial of the contract ends after 180 seconds; the node then restarts in good order. This
// is for a program that never gets that far.
constexpr uint64_t kLongestTrial = 190ull * 1000 * 1000;
// 2026-01-01. A clock before that has not been set.
constexpr int64_t kEarliestTime = 1767225600;

const char* hint_ = "";
esp_timer_handle_t trialTimer = nullptr;

bool isOnTrial() {
  esp_ota_img_states_t state = ESP_OTA_IMG_UNDEFINED;
  const esp_partition_t* running = esp_ota_get_running_partition();
  if (!running || esp_ota_get_state_partition(running, &state) != ESP_OK) return false;
  return state == ESP_OTA_IMG_PENDING_VERIFY || state == ESP_OTA_IMG_NEW;
}

// The bootloader starts the old program again, because this one was never marked as valid.
void onTrialOver(void*) { esp_restart(); }

void startTrialTimer() {
  if (trialTimer || !isOnTrial()) return;
  esp_timer_create_args_t settings = {};
  settings.callback = onTrialOver;
  settings.name = "otcenter";
  if (esp_timer_create(&settings, &trialTimer) == ESP_OK) esp_timer_start_once(trialTimer, kLongestTrial);
}

Reset lastReset() {
  switch (esp_reset_reason()) {
    case ESP_RST_POWERON:
      return Reset::PowerOn;
    case ESP_RST_EXT:
      return Reset::External;
    case ESP_RST_SW:
      return Reset::Software;
    case ESP_RST_PANIC:
      return Reset::Panic;
    case ESP_RST_INT_WDT:
      return Reset::InterruptWatchdog;
    case ESP_RST_TASK_WDT:
      return Reset::TaskWatchdog;
    case ESP_RST_WDT:
      return Reset::Watchdog;
    case ESP_RST_DEEPSLEEP:
      return Reset::DeepSleep;
    case ESP_RST_BROWNOUT:
      return Reset::Brownout;
    case ESP_RST_PWR_GLITCH:
      return Reset::PowerGlitch;
    case ESP_RST_CPU_LOCKUP:
      return Reset::CpuLockup;
    default:
      return Reset::Unknown;
  }
}

class Esp32Board final : public NetworkBoard {
 public:
  Esp32Board() : NetworkBoard(link_, download_) {}

  uint32_t milliseconds() override { return millis(); }

  bool utc(int64_t& seconds) override {
    seconds = static_cast<int64_t>(time(nullptr));
    return seconds >= kEarliestTime;
  }

  void random(uint8_t* out, size_t size) override { esp_fill_random(out, size); }

  void pause(uint32_t milliseconds) override { delay(milliseconds); }

  // --- The watchdog. It watches node.loop(), not only the loop task: a program that runs on
  // without calling it is as unreachable as one that hangs.

  void startWatchdog() override {
    esp_task_wdt_config_t settings = {};
    settings.timeout_ms = kWatchdogTime;
    settings.trigger_panic = true;
#if CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU0
    settings.idle_core_mask |= 1u << 0;
#endif
#if CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU1
    settings.idle_core_mask |= 1u << 1;
#endif
    esp_err_t result = esp_task_wdt_reconfigure(&settings);
    if (result == ESP_ERR_INVALID_STATE) result = esp_task_wdt_init(&settings);
    if (result == ESP_OK) result = esp_task_wdt_add_user("otcenter", &watchdog_);
    hasWatchdog_ = result == ESP_OK;
    if (!hasWatchdog_) hint_ = "the watchdog could not be started";
  }

  void feedWatchdog() override {
    if (hasWatchdog_) esp_task_wdt_reset_user(watchdog_);
  }

  // --- Network.

  bool hasNetwork() override {
    uint32_t address = 0;
    return readAddress(address);
  }

  void address(char* out, size_t capacity) override {
    uint32_t address = 0;
    if (!readAddress(address)) {
      copyText(out, capacity, "");
      return;
    }
    // In network byte order, as it lies in the memory.
    uint8_t part[4];
    memcpy(part, &address, sizeof part);
    snprintf(out, capacity, "%u.%u.%u.%u", part[0], part[1], part[2], part[3]);
  }

  // --- Hash and signature.

  void beginHash() override {
    if (isHashing_) mbedtls_sha256_free(&hash_);
    mbedtls_sha256_init(&hash_);
    isHashing_ = true;
    isHashRight_ = mbedtls_sha256_starts(&hash_, 0) == 0;
  }

  void addToHash(const uint8_t* bytes, size_t size) override {
    isHashRight_ = isHashRight_ && mbedtls_sha256_update(&hash_, bytes, size) == 0;
  }

  // A failure of the hardware gives zeros, which match nothing.
  void endHash(uint8_t out[kHashSize]) override {
    memset(out, 0, kHashSize);
    if (!isHashing_) return;
    if (!isHashRight_ || mbedtls_sha256_finish(&hash_, out) != 0) memset(out, 0, kHashSize);
    mbedtls_sha256_free(&hash_);
    isHashing_ = false;
  }

  bool isSigned(const uint8_t key[kKeySize], const uint8_t hash[kHashSize],
                const uint8_t signature[kSignatureSize]) override {
    mbedtls_ecp_group curve;
    mbedtls_ecp_point point;
    mbedtls_mpi r;
    mbedtls_mpi s;
    mbedtls_ecp_group_init(&curve);
    mbedtls_ecp_point_init(&point);
    mbedtls_mpi_init(&r);
    mbedtls_mpi_init(&s);
    // Reading the point does not check that it lies on the curve.
    const bool isRight = mbedtls_ecp_group_load(&curve, MBEDTLS_ECP_DP_SECP256R1) == 0 &&
                         mbedtls_ecp_point_read_binary(&curve, &point, key, kKeySize) == 0 &&
                         mbedtls_ecp_check_pubkey(&curve, &point) == 0 &&
                         mbedtls_mpi_read_binary(&r, signature, 32) == 0 &&
                         mbedtls_mpi_read_binary(&s, signature + 32, 32) == 0 &&
                         mbedtls_ecdsa_verify(&curve, hash, kHashSize, &point, &r, &s) == 0;
    mbedtls_mpi_free(&s);
    mbedtls_mpi_free(&r);
    mbedtls_ecp_point_free(&point);
    mbedtls_ecp_group_free(&curve);
    return isRight;
  }

  // --- The free program slot.

  uint32_t programRoom() override {
    const esp_partition_t* slot = freeSlot();
    return slot ? slot->size : 0;
  }

  bool beginProgram(uint32_t size) override {
    dropProgram();
    slot_ = freeSlot();
    if (!slot_ || size > slot_->size) return false;
    // Erases block by block while it writes.
    isWriting_ = esp_ota_begin(slot_, OTA_WITH_SEQUENTIAL_WRITES, &update_) == ESP_OK;
    return isWriting_;
  }

  bool writeProgram(const uint8_t* bytes, size_t size) override {
    return isWriting_ && esp_ota_write(update_, bytes, size) == ESP_OK;
  }

  bool endProgram() override {
    if (!isWriting_) return false;
    // Also gives the memory free when the file is not a program.
    isWriting_ = false;
    isWhole_ = esp_ota_end(update_) == ESP_OK;
    return isWhole_;
  }

  void dropProgram() override {
    if (isWriting_) esp_ota_abort(update_);
    isWriting_ = false;
    isWhole_ = false;
  }

  bool selectProgram() override { return isWhole_ && esp_ota_set_boot_partition(slot_) == ESP_OK; }

  // --- The running program.

  bool confirmProgram() override {
    if (esp_ota_mark_app_valid_cancel_rollback() != ESP_OK) return false;
    if (trialTimer) esp_timer_stop(trialTimer);
    return true;
  }

  // Not needed: the program carries its own hash.
  bool readRunningProgram(uint32_t, uint8_t*, size_t) override { return false; }

  void restart() override { esp_restart(); }

  void returnToOldProgram() override {
    esp_ota_mark_app_invalid_rollback_and_reboot();
    // Only gets here when there is no old program. The bootloader has the last word.
    esp_restart();
  }

  // --- Records. The NVS keeps the old value until the new one is whole.

  Stored readRecord(uint8_t which, uint8_t* out, size_t size) override {
    nvs_handle_t store;
    const esp_err_t opened = nvs_open(kStore, NVS_READONLY, &store);
    if (opened == ESP_ERR_NVS_NOT_FOUND) return Stored::Nothing;
    if (opened != ESP_OK) return Stored::Failed;
    size_t found = size;
    const esp_err_t result = nvs_get_blob(store, recordName(which), out, &found);
    nvs_close(store);
    if (result == ESP_ERR_NVS_NOT_FOUND) return Stored::Nothing;
    return result == ESP_OK && found == size ? Stored::Found : Stored::Failed;
  }

  bool writeRecord(uint8_t which, const uint8_t* bytes, size_t size) override {
    nvs_handle_t store;
    if (nvs_open(kStore, NVS_READWRITE, &store) != ESP_OK) return false;
    const bool isWritten = nvs_set_blob(store, recordName(which), bytes, size) == ESP_OK &&
                           nvs_commit(store) == ESP_OK;
    nvs_close(store);
    return isWritten;
  }

  // --- What the board tells about itself.

  void describe(Facts& facts) override {
    copyText(facts.chip, sizeof facts.chip, CONFIG_IDF_TARGET);
    uint8_t mac[6] = {};
    if (esp_read_mac(mac, ESP_MAC_WIFI_STA) == ESP_OK) {
      snprintf(facts.mac, sizeof facts.mac, "%02x:%02x:%02x:%02x:%02x:%02x", mac[0], mac[1], mac[2],
               mac[3], mac[4], mac[5]);
    }
    const esp_app_desc_t* program = esp_app_get_description();
    copyText(facts.project, sizeof facts.project, program->project_name);
    copyText(facts.version, sizeof facts.version, program->version);
    memcpy(facts.elf, program->app_elf_sha256, kHashSize);
    facts.hasElf = true;
    const esp_partition_t* running = esp_ota_get_running_partition();
    if (running) copyText(facts.slot, sizeof facts.slot, running->label);
    esp_chip_info_t chip = {};
    esp_chip_info(&chip);
    facts.revision = chip.revision;
#if CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE
    facts.canReturn = freeSlot() != nullptr;
#endif
    facts.onTrial = isOnTrial();
    reset_ = lastReset();
#if CONFIG_ESP_COREDUMP_ENABLE_TO_FLASH
    // Reads the whole record; once is enough.
    hasCrashRecord_ = esp_core_dump_image_check() == ESP_OK;
#endif
    if (!freeSlot()) hint_ = "no second program slot: choose a partition scheme with OTA";
  }

  void measure(Health& health) override {
    constexpr uint32_t kKind = MALLOC_CAP_INTERNAL | MALLOC_CAP_8BIT;
    health.heap = heap_caps_get_free_size(kKind);
    health.heapMinimum = heap_caps_get_minimum_free_size(kKind);
    health.largestBlock = heap_caps_get_largest_free_block(kKind);
    health.signal = WiFi.RSSI();
    health.reset = reset_;
    health.hasCrashRecord = hasCrashRecord_;
  }

  // --- Pins.

  void pinName(uint8_t pin, char* out, size_t capacity) override {
    snprintf(out, capacity, "GPIO%u", pin);
  }

  int readLevel(uint8_t pin) override {
    if (!GPIO_IS_VALID_GPIO(pin)) return -1;
    const gpio_num_t number = static_cast<gpio_num_t>(pin);
    gpio_io_config_t state = {};
    if (gpio_get_io_config(number, &state) != ESP_OK || !state.ie) return -1;
    return gpio_get_level(number);
  }

  void writeLevel(uint8_t pin, bool level) override { digitalWrite(pin, level ? HIGH : LOW); }

  bool readAnalog(uint8_t pin, double& value) override {
    adc_unit_t unit = ADC_UNIT_1;
    adc_channel_t channel = ADC_CHANNEL_0;
    // The core does not notice a pin without a converter; and the second converter belongs to
    // the Wi-Fi radio, so that its value would often be a wrong 0.
    if (adc_oneshot_io_to_channel(pin, &unit, &channel) != ESP_OK || unit != ADC_UNIT_1) {
      hint_ = "an analog pin has no value: only pins of the first converter (ADC1) work with Wi-Fi";
      return false;
    }
    value = analogReadMilliVolts(pin);
    return true;
  }

  const char* analogUnit(uint8_t) override { return "mV"; }

 private:
  static constexpr const char* kStore = "otcenter";

  static const char* recordName(uint8_t which) { return which == 0 ? "job0" : "job1"; }

  static bool readAddress(uint32_t& address) {
    esp_netif_t* network = esp_netif_get_default_netif();
    esp_netif_ip_info_t info = {};
    if (!network || !esp_netif_is_netif_up(network)) return false;
    if (esp_netif_get_ip_info(network, &info) != ESP_OK) return false;
    address = info.ip.addr;
    return address != 0;
  }

  // With a single slot the chip names the running one.
  static const esp_partition_t* freeSlot() {
    const esp_partition_t* slot = esp_ota_get_next_update_partition(nullptr);
    return slot == esp_ota_get_running_partition() ? nullptr : slot;
  }

  Esp32Connection link_;
  Esp32Connection download_;
  esp_task_wdt_user_handle_t watchdog_ = nullptr;
  bool hasWatchdog_ = false;
  mbedtls_sha256_context hash_;
  bool isHashing_ = false;
  bool isHashRight_ = false;
  const esp_partition_t* slot_ = nullptr;
  esp_ota_handle_t update_ = 0;
  bool isWriting_ = false;
  bool isWhole_ = false;
  Reset reset_ = Reset::Unknown;
  bool hasCrashRecord_ = false;
};

}  // namespace

Board& board() {
  static Esp32Board theBoard;
  return theBoard;
}

void joinWifi(const char* name, const char* password) {
  // Before the first use of the radio: the password stays in the memory.
  WiFi.persistent(false);
  WiFi.mode(WIFI_STA);
  WiFi.setAutoReconnect(true);
  WiFi.begin(name, password);
}

void rejoinWifi() { WiFi.reconnect(); }

const char* problem() { return ""; }

const char* hint() { return hint_; }

}  // namespace otc::chip

// The core asks this before setup(). "Later" leaves a new program on trial until OTCenter has
// confirmed it; without it the core would mark every program as valid by itself.
extern "C" bool verifyRollbackLater() {
  otc::chip::startTrialTimer();
  return true;
}

#endif
