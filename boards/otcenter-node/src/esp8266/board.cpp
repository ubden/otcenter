#if defined(ESP8266)

#include <Arduino.h>
#include <ESP8266WiFi.h>
#include <LittleFS.h>
#include <Ticker.h>
#include <Updater.h>

#include <cstring>
#include <ctime>

#include <bearssl/bearssl_ec.h>
#include <bearssl/bearssl_hash.h>
#include <flash_hal.h>
#include <user_interface.h>

#include "../otc/chip.h"
#include "../otc/network_board.h"
#include "../otc/text.h"
#include "connection.h"
#include "crypto_stack.h"

// The largest TLS records that the two servers send. The broker's messages for a board are
// short. OTCenter puts at most 4096 bytes into a record, so that they fit here; with a smaller
// value every download fails.
#ifndef OTC_LINK_RECORD
#define OTC_LINK_RECORD 4096
#endif
#ifndef OTC_DOWNLOAD_RECORD
#define OTC_DOWNLOAD_RECORD 4096
#endif

namespace otc::chip {

namespace {

constexpr uint32_t kWatchdogSeconds = 30;
// 2026-01-01. A clock before that has not been set.
constexpr int64_t kEarliestTime = 1767225600;

volatile uint32_t hungrySeconds = 0;

// Runs every second beside the program. A program that hangs without giving the system a turn
// is caught by the chip itself after a few seconds; this is for one that only forgot node.loop().
void watch() {
  if (++hungrySeconds < kWatchdogSeconds) return;
  // Stays here until the watchdog of the chip bites: then the next start knows the reason.
  while (hungrySeconds >= kWatchdogSeconds) {
  }
}

Reset lastReset() {
  switch (ESP.getResetInfoPtr()->reason) {
    case REASON_DEFAULT_RST:
      return Reset::PowerOn;
    case REASON_WDT_RST:
    case REASON_SOFT_WDT_RST:
      return Reset::Watchdog;
    case REASON_EXCEPTION_RST:
      return Reset::Panic;
    case REASON_SOFT_RESTART:
      return Reset::Software;
    case REASON_DEEP_SLEEP_AWAKE:
      return Reset::DeepSleep;
    case REASON_EXT_SYS_RST:
      return Reset::External;
    default:
      return Reset::Unknown;
  }
}

class Esp8266Board final : public NetworkBoard {
 public:
  Esp8266Board()
      : NetworkBoard(link_, download_), link_(OTC_LINK_RECORD), download_(OTC_DOWNLOAD_RECORD) {}

  const char* problem() const {
    if (download_.isShortOfMemory()) return "not enough memory for the download; see README, ESP8266";
    if (link_.isShortOfMemory()) return "not enough memory for a connection with TLS; see README, ESP8266";
    if (download_.isRecordTooLarge()) return "OTCenter sends TLS records larger than OTC_DOWNLOAD_RECORD";
    if (link_.isRecordTooLarge()) return "the MQTT broker sends TLS records larger than OTC_LINK_RECORD";
    return "";
  }
  const char* hint() const { return hint_; }

  uint32_t milliseconds() override { return millis(); }

  bool utc(int64_t& seconds) override {
    seconds = static_cast<int64_t>(time(nullptr));
    return seconds >= kEarliestTime;
  }

  void random(uint8_t* out, size_t size) override { ESP.random(out, size); }

  void pause(uint32_t milliseconds) override { delay(milliseconds); }

  void startWatchdog() override {
    hungrySeconds = 0;
    watchdog_.attach(1.0f, watch);
  }

  // Also the watchdog of the chip, which bites after about three seconds without a turn for the
  // system: calculating the hash of the program in begin() can take that long.
  void feedWatchdog() override {
    hungrySeconds = 0;
    ESP.wdtFeed();
  }

  // --- Network.

  bool hasNetwork() override { return WiFi.localIP().isSet(); }

  void address(char* out, size_t capacity) override {
    const IPAddress address = WiFi.localIP();
    if (address.isSet()) {
      snprintf(out, capacity, "%u.%u.%u.%u", address[0], address[1], address[2], address[3]);
    } else {
      copyText(out, capacity, "");
    }
  }

  // --- Hash and signature.

  void beginHash() override { br_sha256_init(&hash_); }
  void addToHash(const uint8_t* bytes, size_t size) override { br_sha256_update(&hash_, bytes, size); }
  void endHash(uint8_t out[kHashSize]) override { br_sha256_out(&hash_, out); }

  bool isSigned(const uint8_t key[kKeySize], const uint8_t hash[kHashSize],
                const uint8_t signature[kSignatureSize]) override {
    if (!takeCryptoStack()) return false;
    uint8_t point[kKeySize];
    memcpy(point, key, kKeySize);
    const br_ec_public_key known = {BR_EC_secp256r1, point, kKeySize};
    bool isRight = false;
    // BearSSL itself refuses a point that does not lie on the curve.
    auto verify = [&] {
      isRight = br_ecdsa_i15_vrfy_raw(&br_ec_p256_m15, hash, kHashSize, &known, signature, kSignatureSize) == 1;
    };
    onCryptoStack(verify);
    giveCryptoStack();
    return isRight;
  }

  // --- The free part of the flash. The Updater of the core writes there; the bootloader copies
  // the program to its place at the next start, but only when Update.end() has said so. That
  // needs the last byte, and this board gives it only in selectProgram().

  uint32_t programRoom() override { return ESP.getFreeSketchSpace(); }

  bool beginProgram(uint32_t size) override {
    dropProgram();
    if (size < 2 || !Update.begin(size)) return false;
    size_ = size;
    written_ = 0;
    return true;
  }

  bool writeProgram(const uint8_t* bytes, size_t size) override {
    if (size_ == 0 || size > size_ - written_) return false;
    if (size == 0) return true;
    const bool isEnd = written_ + size == size_;
    if (isEnd) lastByte_ = bytes[size - 1];
    const size_t now = isEnd ? size - 1 : size;
    // The Updater does not change the bytes; only its declaration says that it might.
    if (now > 0 && Update.write(const_cast<uint8_t*>(bytes), now) != now) return false;
    written_ += static_cast<uint32_t>(size);
    return true;
  }

  bool endProgram() override { return size_ > 0 && written_ == size_ && !Update.hasError(); }

  void dropProgram() override {
    // An update without its last byte cannot become valid: this only forgets it.
    if (size_ > 0) Update.end(false);
    size_ = 0;
    written_ = 0;
  }

  bool selectProgram() override {
    if (!endProgram()) return false;
    size_ = 0;
    return Update.write(&lastByte_, 1) == 1 && Update.end(false);
  }

  // --- The running program. There is no way back to the one before.

  bool confirmProgram() override { return true; }

  bool readRunningProgram(uint32_t at, uint8_t* out, size_t size) override {
    return at % 4 == 0 && ESP.flashRead(at, out, size);
  }

  void restart() override { ESP.restart(); }
  void returnToOldProgram() override { ESP.restart(); }

  // --- Records: two small files. LittleFS keeps the old content until the new one is whole.

  Stored readRecord(uint8_t which, uint8_t* out, size_t size) override {
    if (!openStore()) return Stored::Failed;
    if (!LittleFS.exists(recordName(which))) return Stored::Nothing;
    File file = LittleFS.open(recordName(which), "r");
    if (!file) return Stored::Failed;
    const size_t found = file.size();
    const bool isRead = found == size && file.read(out, size) == static_cast<int>(size);
    file.close();
    // Empty: the power went away before the very first content was written.
    if (found == 0) return Stored::Nothing;
    return isRead ? Stored::Found : Stored::Failed;
  }

  bool writeRecord(uint8_t which, const uint8_t* bytes, size_t size) override {
    if (!openStore()) return false;
    File file = LittleFS.open(recordName(which), "w");
    if (!file) return false;
    const bool isWritten = file.write(bytes, size) == size;
    file.close();
    // close() does not say whether it worked.
    return isWritten && hasContent(which, bytes, size);
  }

  // --- What the board tells about itself.

  void describe(Facts& facts) override {
    copyText(facts.chip, sizeof facts.chip, "esp8266");
    uint8_t mac[6] = {};
    if (wifi_get_macaddr(STATION_IF, mac)) {
      snprintf(facts.mac, sizeof facts.mac, "%02x:%02x:%02x:%02x:%02x:%02x", mac[0], mac[1], mac[2],
               mac[3], mac[4], mac[5]);
    }
    reset_ = lastReset();
  }

  void measure(Health& health) override {
    health.heap = ESP.getFreeHeap();
#if defined(UMM_INFO)
    health.largestBlock = ESP.getMaxFreeBlockSize();
#endif
    health.signal = WiFi.isConnected() ? WiFi.RSSI() : 0;
    health.reset = reset_;
  }

  // --- Pins.

  void pinName(uint8_t pin, char* out, size_t capacity) override {
    if (pin == A0) {
      copyText(out, capacity, "A0");
    } else {
      snprintf(out, capacity, "GPIO%u", pin);
    }
  }

  int readLevel(uint8_t pin) override { return pin <= 16 ? digitalRead(pin) : -1; }
  void writeLevel(uint8_t pin, bool level) override { digitalWrite(pin, level ? HIGH : LOW); }

  bool readAnalog(uint8_t pin, double& value) override {
    if (pin != A0) {
      hint_ = "an analog pin has no value: this chip only has A0";
      return false;
    }
    value = analogRead(A0);
    return true;
  }

  // What a step means depends on the resistors of the board.
  const char* analogUnit(uint8_t) override { return ""; }

 private:
  static const char* recordName(uint8_t which) { return which == 0 ? "/otcenter0" : "/otcenter1"; }

  static bool hasContent(uint8_t which, const uint8_t* bytes, size_t size) {
    File file = LittleFS.open(recordName(which), "r");
    if (!file) return false;
    bool isSame = file.size() == size;
    for (size_t i = 0; isSame && i < size; ++i) isSame = file.read() == bytes[i];
    file.close();
    return isSame;
  }

  // The area for files. A new chip is empty there and gets a file system. Anything else that
  // cannot be read is left alone: it may belong to somebody, and an old job must not come again
  // because the memory was wiped.
  bool openStore() {
    if (isStoreOpen_) return true;
    if (FS_PHYS_SIZE == 0) {
      hint_ = "no area for files: choose a flash size with FS; until then every load is refused";
      return false;
    }
    LittleFS.setConfig(LittleFSConfig(false));
    isStoreOpen_ = LittleFS.begin();
    if (!isStoreOpen_ && isAreaEmpty()) isStoreOpen_ = LittleFS.format() && LittleFS.begin();
    if (!isStoreOpen_) hint_ = "the area for files holds something else: load once with 'Erase Flash: All'";
    return isStoreOpen_;
  }

  static bool isAreaEmpty() {
    constexpr uint32_t kLook = 16384;
    alignas(4) uint8_t piece[256];
    const uint32_t end = FS_PHYS_SIZE < kLook ? FS_PHYS_SIZE : kLook;
    for (uint32_t at = 0; at < end; at += sizeof piece) {
      if (!ESP.flashRead(FS_PHYS_ADDR + at, piece, sizeof piece)) return false;
      for (uint8_t byte : piece) {
        if (byte != 0xFF) return false;
      }
    }
    return true;
  }

  Esp8266Connection link_;
  Esp8266Connection download_;
  Ticker watchdog_;
  br_sha256_context hash_;
  uint32_t size_ = 0;
  uint32_t written_ = 0;
  uint8_t lastByte_ = 0;
  bool isStoreOpen_ = false;
  Reset reset_ = Reset::Unknown;
  const char* hint_ = "";
};

Esp8266Board& theBoard() {
  static Esp8266Board board;
  return board;
}

}  // namespace

Board& board() { return theBoard(); }

void joinWifi(const char* name, const char* password) {
  // Before the first use of the radio: the password stays in the memory.
  WiFi.persistent(false);
  WiFi.mode(WIFI_STA);
  WiFi.setAutoReconnect(true);
  WiFi.begin(name, password);
}

void rejoinWifi() { WiFi.reconnect(); }

const char* problem() { return theBoard().problem(); }

const char* hint() { return theBoard().hint(); }

}  // namespace otc::chip

#endif
