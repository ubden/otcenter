#include "chip.h"

#include "Arduino.h"
#include "ESP8266WiFi.h"
#include "LittleFS.h"
#include "StackThunk.h"
#include "Ticker.h"
#include "Updater.h"
#include "bearssl/bearssl_ssl.h"
#include "check.h"
#include "flash_hal.h"
#include "lwip/tcp.h"

FakeEsp8266 chip;
FakeSerial Serial;
EspClass ESP;
ESP8266WiFiClass WiFi;
FS LittleFS;
UpdaterClass Update;
uint32_t fakeFilesSize = 0x100000;

namespace {

dns_found_callback waitingAnswer = nullptr;
void* waitingArgument = nullptr;
int stackDepth = 0;
int pbufs = 0;
bool isMounted = false;
bool isAutoFormat = true;
std::function<void()> tick;

struct Connection {
  tcp_pcb pcb = {};
  bool isUsed = false;
  bool isConnecting = false;
  bool isGreeted = false;
  bool isEndSaid = false;
  void* argument = nullptr;
  tcp_connected_fn connected = nullptr;
  tcp_recv_fn receive = nullptr;
  tcp_err_fn fail = nullptr;
} connection;

// The second stack must not be left, and lwIP must not be called from it.
void needsStack() { CHECK(stackDepth == 1 && chip.stackUsers > 0); }
void needsNoStack() { CHECK(stackDepth == 0); }

}  // namespace

// --- Arduino

uint32_t millis() { return chip.tick; }
void delay(uint32_t milliseconds) {
  needsNoStack();
  chip.tick += milliseconds;
  network();
}
void pinMode(uint8_t, uint8_t) {}
void digitalWrite(uint8_t pin, uint8_t level) { chip.levels[pin] = level; }
int digitalRead(uint8_t pin) { return chip.levels[pin]; }
int analogRead(uint8_t) { return 512; }
void configTime(int, int, const char*, const char*, const char*) {}

void EspClass::wdtFeed() { needsNoStack(); }
void EspClass::restart() { ++chip.restarts; }
uint32_t EspClass::getFreeHeap() { return chip.heap; }
uint32_t EspClass::getMaxFreeBlockSize() { return chip.heap * 9 / 10; }
uint32_t EspClass::getFreeSketchSpace() { return 0x80000; }
rst_info* EspClass::getResetInfoPtr() {
  static rst_info info;
  info.reason = static_cast<uint32_t>(chip.reason);
  return &info;
}
bool EspClass::flashRead(uint32_t address, uint8_t* out, size_t size) {
  CHECK(address % 4 == 0);
  memset(out, address >= FS_PHYS_ADDR && !chip.isAreaEmpty ? 0x55 : 0xFF, size);
  return true;
}
uint8_t* EspClass::random(uint8_t* out, const size_t size) {
  memset(out, 0x5A, size);
  return out;
}

void ESP8266WiFiClass::persistent(bool persistent) { chip.wifi.push_back(persistent ? "keep" : "do not keep"); }
bool ESP8266WiFiClass::mode(WiFiMode_t mode) {
  chip.wifi.push_back(mode == WIFI_STA ? "station" : "other");
  return true;
}
bool ESP8266WiFiClass::setAutoReconnect(bool) { return true; }
wl_status_t ESP8266WiFiClass::begin(const char* ssid, const char* passphrase, int32_t, const uint8_t*, bool) {
  chip.wifi.push_back(std::string("begin ") + ssid + " " + passphrase);
  return WL_DISCONNECTED;
}
bool ESP8266WiFiClass::reconnect() {
  chip.wifi.push_back("again");
  return true;
}
bool ESP8266WiFiClass::isConnected() { return chip.hasAddress; }
IPAddress ESP8266WiFiClass::localIP() { return IPAddress(chip.hasAddress ? 0x3300A8C0 : 0); }
int8_t ESP8266WiFiClass::RSSI() { return chip.hasAddress ? -61 : 31; }
extern "C" bool wifi_get_macaddr(uint8_t, uint8_t* mac) {
  const uint8_t kMac[6] = {0x34, 0x85, 0x18, 0x00, 0x11, 0x22};
  memcpy(mac, kMac, 6);
  return true;
}

void Ticker::attach(float seconds, callback_function_t callback) {
  CHECK(seconds == 1.0f);
  tick = callback;
  chip.everySecond = [] { tick(); };
}
void Ticker::detach() {}

// --- Files. A file only changes when it is closed.

File::File(const char* path, bool isWriting) : path_(path), isOpen_(true), isWriting_(isWriting) {
  if (!isWriting) content_ = chip.files[path_];
}
size_t File::write(const uint8_t* bytes, size_t size) {
  content_.append(reinterpret_cast<const char*>(bytes), size);
  return size;
}
int File::read() { return at_ < content_.size() ? static_cast<uint8_t>(content_[at_++]) : -1; }
int File::read(uint8_t* out, size_t size) {
  if (size > content_.size() - at_) size = content_.size() - at_;
  memcpy(out, content_.data() + at_, size);
  at_ += size;
  return static_cast<int>(size);
}
size_t File::size() const { return content_.size(); }
void File::close() {
  if (isOpen_ && isWriting_ && !chip.losesWrites) chip.files[path_] = content_;
  isOpen_ = false;
}
bool FS::setConfig(const FSConfig& cfg) {
  CHECK(cfg._type == LittleFSConfig::FSId);
  isAutoFormat = cfg._autoFormat;
  return true;
}
bool FS::begin() {
  if (!chip.isFormatted && isAutoFormat) format();
  isMounted = chip.isFormatted;
  return isMounted;
}
bool FS::format() {
  ++chip.formats;
  chip.files.clear();
  chip.isFormatted = true;
  return true;
}
File FS::open(const char* path, const char* mode) {
  CHECK(isMounted);
  if (mode[0] == 'r' && !exists(path)) return File();
  return File(path, mode[0] == 'w');
}
bool FS::exists(const char* path) { return chip.files.count(path) > 0; }

// --- The Updater

bool UpdaterClass::begin(size_t size, int, int, uint8_t) {
  if (chip.updateSize != 0) return false;
  chip.updateSize = static_cast<uint32_t>(size);
  chip.update.clear();
  return true;
}
size_t UpdaterClass::write(uint8_t* bytes, size_t size) {
  if (chip.update.size() + size > chip.updateSize) return 0;
  chip.update.append(reinterpret_cast<char*>(bytes), size);
  return size;
}
bool UpdaterClass::end(bool evenIfRemaining) {
  const bool isWhole = chip.updateSize > 0 && (evenIfRemaining || chip.update.size() == chip.updateSize);
  chip.updateSize = 0;
  if (!isWhole || !chip.isUpdateRight) return false;
  ++chip.copies;
  return true;
}
bool UpdaterClass::hasError() { return false; }

extern "C" {

// --- The second stack

void stack_thunk_add_ref() {
  if (chip.stackUsers++ > 0) return;
  if (chip.heap < 6200) {
    chip.hasAborted = true;
  } else {
    chip.heap -= 6200;
  }
}
void stack_thunk_del_ref() {
  CHECK(chip.stackUsers > 0);
  if (--chip.stackUsers == 0) chip.heap += 6200;
}
uint32_t stack_thunk_get_refcnt() { return chip.stackUsers; }
void fake_enter_stack() {
  CHECK(chip.stackUsers > 0 && stackDepth == 0);
  ++stackDepth;
}
void fake_leave_stack() { --stackDepth; }

// --- lwIP

err_t dns_gethostbyname_addrtype(const char* name, ip_addr_t* out, dns_found_callback found, void* argument,
                                 uint8_t) {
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

uint8_t pbuf_free(pbuf* p) {
  uint8_t count = 0;
  while (p) {
    CHECK(p->ref > 0);
    if (--p->ref > 0) break;
    pbuf* next = p->next;
    delete[] static_cast<uint8_t*>(p->payload);
    delete p;
    --pbufs;
    ++count;
    p = next;
  }
  return count;
}
void pbuf_cat(pbuf* head, pbuf* tail) {
  pbuf* p = head;
  for (; p->next; p = p->next) p->tot_len = static_cast<uint16_t>(p->tot_len + tail->tot_len);
  p->tot_len = static_cast<uint16_t>(p->tot_len + tail->tot_len);
  p->next = tail;
}
void pbuf_ref(pbuf* p) { ++p->ref; }

tcp_pcb* tcp_new(void) {
  needsNoStack();
  CHECK(!connection.isUsed);
  connection = Connection();
  connection.isUsed = true;
  connection.pcb.snd_buf = chip.sendRoom;
  return &connection.pcb;
}
void tcp_arg(tcp_pcb*, void* argument) { connection.argument = argument; }
void tcp_recv(tcp_pcb*, tcp_recv_fn receive) { connection.receive = receive; }
void tcp_err(tcp_pcb*, tcp_err_fn fail) { connection.fail = fail; }
void tcp_recved(tcp_pcb*, uint16_t) { needsNoStack(); }
err_t tcp_connect(tcp_pcb*, const ip_addr_t* address, uint16_t, tcp_connected_fn connected) {
  CHECK(address->u_addr.ip4.addr == chip.server.address);
  connection.isConnecting = true;
  connection.connected = connected;
  return ERR_OK;
}
err_t tcp_write(tcp_pcb* pcb, const void* bytes, uint16_t size, uint8_t flags) {
  needsNoStack();
  CHECK(pcb == &connection.pcb && connection.isUsed && flags == TCP_WRITE_FLAG_COPY && size <= pcb->snd_buf);
  chip.server.take(static_cast<const uint8_t*>(bytes), size);
  pcb->snd_buf = static_cast<uint16_t>(pcb->snd_buf - size);
  return ERR_OK;
}
err_t tcp_output(tcp_pcb*) { return ERR_OK; }
err_t tcp_close(tcp_pcb* pcb) {
  needsNoStack();
  CHECK(pcb == &connection.pcb && connection.isUsed);
  connection.isUsed = false;
  return ERR_OK;
}
void tcp_abort(tcp_pcb*) {
  needsNoStack();
  connection.isUsed = false;
  ++chip.aborts;
}

// --- BearSSL: hashes and signature

const br_hash_class br_sha256_vtable = {sizeof(br_sha256_context)};
const br_ec_impl br_ec_p256_m15 = {1u << BR_EC_secp256r1};

// One hash at a time for each context: the bytes are kept on the side.
static std::map<const br_sha256_context*, std::string>& hashed() {
  static std::map<const br_sha256_context*, std::string> all;
  return all;
}
void br_sha256_init(br_sha256_context* ctx) { hashed()[ctx].clear(); }
void br_sha256_update(br_sha256_context* ctx, const void* bytes, size_t size) {
  hashed()[ctx].append(static_cast<const char*>(bytes), size);
}
void br_sha256_out(const br_sha256_context* ctx, void* out) {
  const std::string& bytes = hashed()[ctx];
  Sha256 hash;
  hash.begin();
  hash.add(reinterpret_cast<const uint8_t*>(bytes.data()), bytes.size());
  hash.end(static_cast<uint8_t*>(out));
}
uint32_t br_ecdsa_i15_vrfy_raw(const br_ec_impl*, const void* hash, size_t hashSize, const br_ec_public_key* key,
                               const void* signature, size_t size) {
  needsStack();
  CHECK(hashSize == 32 && size == 64 && key->curve == BR_EC_secp256r1 && key->qlen == 65);
  return verifyP256(key->q, static_cast<const uint8_t*>(hash), static_cast<const uint8_t*>(signature)) ? 1 : 0;
}

void br_x509_decoder_init(br_x509_decoder_context* ctx, void (*)(void*, const void*, size_t), void*,
                          void (*)(void*, const void*, size_t), void*) {
  ctx->size = 0;
}
void br_x509_decoder_push(br_x509_decoder_context* ctx, const void*, size_t size) {
  needsStack();
  ctx->size += size;
}
br_x509_pkey* br_x509_decoder_get_pkey(br_x509_decoder_context* ctx) { return &ctx->pkey; }
int br_x509_decoder_last_error(br_x509_decoder_context* ctx) { return ctx->size > 0 ? 0 : BR_ERR_X509_TRUNCATED; }

// --- BearSSL: a toy instead of TLS. The client says "HELLO;". The server answers with records:
// one letter, two bytes of length, the content. C: a certificate, E: the end of the chain,
// D: data, F: the end. The client puts its data into records D.

void br_tls12_sha256_prf(void*, size_t, const void*, size_t) {}
void br_ssl_client_zero(br_ssl_client_context* cc) { *cc = {}; }
void br_ssl_engine_set_suites(br_ssl_engine_context* cc, const uint16_t*, size_t count) {
  cc->parts |= count > 0 ? 4 : 0;
}
void br_ssl_engine_set_default_rsavrfy(br_ssl_engine_context* cc) { cc->parts |= 8; }
void br_ssl_engine_set_default_ecdsa(br_ssl_engine_context* cc) { cc->parts |= 16; }
void br_ssl_engine_set_default_aes_gcm(br_ssl_engine_context* cc) { cc->parts |= 32; }
void br_ssl_engine_set_default_chapol(br_ssl_engine_context* cc) { cc->parts |= 64; }
void br_ssl_engine_set_buffers_bidi(br_ssl_engine_context* cc, void* in, size_t inSize, void* out, size_t outSize) {
  cc->input = static_cast<unsigned char*>(in);
  cc->inputSize = inSize;
  cc->output = static_cast<unsigned char*>(out);
  cc->outputSize = outSize;
}
void br_ssl_engine_inject_entropy(br_ssl_engine_context* cc, const void*, size_t size) { cc->isSeeded = size >= 32; }
int br_ssl_client_reset(br_ssl_client_context* cc, const char* name, int) {
  needsStack();
  br_ssl_engine_context& e = cc->eng;
  CHECK(e.parts == 127 && e.isSeeded && e.x509ctx && e.versions == 0x03030303);
  chip.server.nameInTls = name ? name : "";
  memcpy(e.output, "HELLO;", 6);
  e.outputFill = 6;
  (*e.x509ctx)->start_chain(e.x509ctx, name);
  return 1;
}

namespace {

size_t recordSize(const br_ssl_engine_context* e) {
  return e->inputFill < 3 ? 0 : 3 + (static_cast<size_t>(e->input[1]) << 8 | e->input[2]);
}
bool holdsData(const br_ssl_engine_context* e) {
  return e->inputFill >= 3 && e->inputFill == recordSize(e) && e->input[0] == 'D';
}

}  // namespace

unsigned br_ssl_engine_current_state(const br_ssl_engine_context* e) {
  if (e->isClosed) return BR_SSL_CLOSED;
  unsigned state = 0;
  if (e->outputFill > 0) state |= BR_SSL_SENDREC;
  if (holdsData(e)) {
    state |= BR_SSL_RECVAPP;
  } else {
    state |= BR_SSL_RECVREC;
  }
  if (e->isDone && e->outputFill == 0) state |= BR_SSL_SENDAPP;
  return state;
}
unsigned char* br_ssl_engine_sendrec_buf(const br_ssl_engine_context* e, size_t* size) {
  *size = e->outputFill;
  return e->output;
}
void br_ssl_engine_sendrec_ack(br_ssl_engine_context* e, size_t size) {
  needsStack();
  memmove(e->output, e->output + size, e->outputFill - size);
  e->outputFill -= size;
}
unsigned char* br_ssl_engine_recvrec_buf(const br_ssl_engine_context* e, size_t* size) {
  const size_t whole = e->inputFill < 3 ? 3 : recordSize(e);
  *size = whole - e->inputFill;
  return e->input + e->inputFill;
}
void br_ssl_engine_recvrec_ack(br_ssl_engine_context* e, size_t size) {
  needsStack();
  e->inputFill += size;
  if (e->inputFill < 3) return;
  const size_t whole = recordSize(e);
  if (whole > e->inputSize) {
    e->error = BR_ERR_TOO_LARGE;
    e->isClosed = true;
    return;
  }
  if (e->inputFill < whole || e->input[0] == 'D') return;
  const br_x509_class* judge = *e->x509ctx;
  if (e->input[0] == 'C') {
    judge->start_cert(e->x509ctx, static_cast<uint32_t>(whole - 3));
    // In pieces, as in the real library.
    for (size_t at = 3; at < whole; at += 10) {
      judge->append(e->x509ctx, e->input + at, whole - at < 10 ? whole - at : 10);
    }
    judge->end_cert(e->x509ctx);
  } else if (e->input[0] == 'E') {
    if (judge->end_chain(e->x509ctx) == 0) {
      unsigned usages = 0;
      CHECK(judge->get_pkey(e->x509ctx, &usages) && (usages & BR_KEYTYPE_SIGN));
      e->isDone = true;
    } else {
      CHECK(!judge->get_pkey(e->x509ctx, nullptr) || chip.server.certificate.empty());
      e->isClosed = true;
    }
  } else {
    e->isClosed = true;
  }
  e->inputFill = 0;
}
unsigned char* br_ssl_engine_recvapp_buf(const br_ssl_engine_context* e, size_t* size) {
  *size = e->inputFill - 3 - e->taken;
  return e->input + 3 + e->taken;
}
void br_ssl_engine_recvapp_ack(br_ssl_engine_context* e, size_t size) {
  needsStack();
  e->taken += size;
  if (e->taken < e->inputFill - 3) return;
  e->taken = 0;
  e->inputFill = 0;
}
unsigned char* br_ssl_engine_sendapp_buf(const br_ssl_engine_context* e, size_t* size) {
  *size = e->outputSize - 3 - e->pending;
  return e->output + 3 + e->pending;
}
void br_ssl_engine_sendapp_ack(br_ssl_engine_context* e, size_t size) {
  needsStack();
  e->pending += size;
}
void br_ssl_engine_flush(br_ssl_engine_context* e, int) {
  needsStack();
  if (e->pending == 0) return;
  e->output[0] = 'D';
  e->output[1] = static_cast<unsigned char>(e->pending >> 8);
  e->output[2] = static_cast<unsigned char>(e->pending);
  e->outputFill = 3 + e->pending;
  e->pending = 0;
}
void br_ssl_engine_close(br_ssl_engine_context* e) {
  needsStack();
  e->isClosed = true;
}

}  // extern "C"

// --- The network

void answerNames() {
  ip_addr_t address = {};
  address.u_addr.ip4.addr = chip.server.address;
  const dns_found_callback answer = waitingAnswer;
  waitingAnswer = nullptr;
  if (answer) answer("", chip.server.isNameKnown ? &address : nullptr, waitingArgument);
}

void breakConnection() {
  if (!connection.isUsed) return;
  connection.isUsed = false;
  if (connection.fail) connection.fail(connection.argument, -14);
}

void network() {
  Connection& c = connection;
  if (!c.isUsed) return;
  if (c.isConnecting) {
    c.isConnecting = false;
    if (!chip.server.isListening) {
      breakConnection();
      return;
    }
    chip.server.connect();
    c.connected(c.argument, &c.pcb, ERR_OK);
    return;
  }
  c.pcb.snd_buf = chip.sendRoom;
  uint8_t bytes[600];
  const size_t size = chip.server.give(bytes, chip.pieceSize);
  if (size > 0) {
    pbuf* p = new pbuf();
    p->payload = new uint8_t[size];
    memcpy(p->payload, bytes, size);
    p->len = p->tot_len = static_cast<uint16_t>(size);
    p->ref = 1;
    ++pbufs;
    c.receive(c.argument, &c.pcb, p, ERR_OK);
  } else if (chip.server.endsThen && !c.isEndSaid) {
    c.isEndSaid = true;
    c.receive(c.argument, &c.pcb, nullptr, ERR_OK);
  }
}

int openPbufs() { return pbufs; }
