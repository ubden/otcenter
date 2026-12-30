// A board in memory, with a broker that does exactly what a test wants, and with its own clock.
#pragma once

#include <deque>
#include <map>
#include <string>
#include <vector>

#include "otc/node.h"
#include "windows_crypto.h"

struct Published {
  std::string topic;
  std::string text;
  int qos = 0;
  bool isKept = false;
  bool isRepetition = false;
  uint16_t id = 0;
};

// The other end of the connection. Reads what the library sends with a decoder of its own.
class FakeBroker {
 public:
  bool answersHello = true;
  bool answersSubscription = true;
  bool confirms = true;
  bool answersPing = true;
  uint8_t code = 0;
  uint8_t granted = 1;

  int hellos = 0;
  int subscriptions = 0;
  int pings = 0;
  int goodbyes = 0;
  std::string lastHello;  // The whole packet behind its length.
  std::vector<Published> published;
  std::vector<uint16_t> confirmed;  // Ids of our messages that the board has confirmed.
  bool isBroken = false;            // The board has sent something that is not MQTT.

  void connect();
  void take(const uint8_t* bytes, size_t size);
  // Sends a message to the board.
  void send(const std::string& topic, const std::string& text, int qos = 1, bool isKept = false,
            uint16_t id = 0);
  void sendRaw(const std::string& bytes);
  static std::string packet(uint8_t first, const std::string& body);
  static std::string field(const std::string& text);

  std::deque<uint8_t> toBoard;

 private:
  void handle(uint8_t first, const std::string& body);
  std::string fromBoard_;
  uint16_t nextId_ = 100;
};

struct Download {
  std::string file;
  size_t announced = 0;  // What the server says is the size; it may lie.
  bool works = true;
  bool stops = false;    // Sends nothing more at `stopsAt`.
  bool breaks = false;   // The connection breaks at `stopsAt`.
  size_t stopsAt = 0;
  uint32_t pause = 0;    // Milliseconds between two pieces.
  size_t atOnce = 100000;
};

class FakeBoard final : public otc::Board {
 public:
  uint32_t tick = 1000;
  bool knowsTime = true;
  int64_t time = 1798000000;
  bool isConnected = true;     // To the network.
  bool isReachable = true;     // The broker.
  bool isOpening = false;      // Never gets further.
  size_t writeAtOnce = 100000; // Bytes the connection takes in one call; 0: none.
  size_t readAtOnce = 100000;
  FakeBroker broker;
  otc::Facts facts;
  otc::Health health;
  std::map<int, int> levels;
  std::map<int, double> measured;
  std::vector<std::pair<int, bool>> written;
  std::vector<std::string> log;  // What happened to the programs, in order.
  std::map<std::string, Download> downloads;
  std::string slot;
  uint32_t room = 2000000;
  bool canSelect = true;
  bool canConfirm = true;
  bool canBegin = true;
  bool canStore = true;
  bool canEnd = true;
  bool canWriteRecord = true;
  bool canReadRecord = true;
  std::string records[2];
  std::string running;           // The running program in the flash.
  int openings = 0;
  int watchdogMeals = 0;
  bool isOpen = false;
  uint32_t signatureTime = 0;    // Milliseconds that one check of a signature takes.
  int signatureChecks = 0;
  // The rule of mbedTLS: after a refused write the same bytes have to come again.
  std::string refused;
  // That rule, or more bytes for the program slot than were announced.
  bool isRuleBroken = false;

  FakeBoard();
  // The broker or the network cuts the connection.
  void cut() { isOpen = false; }

  uint32_t milliseconds() override { return tick; }
  bool utc(int64_t& seconds) override;
  void random(uint8_t* out, size_t size) override;
  void pause(uint32_t milliseconds) override;
  void startWatchdog() override { log.push_back("watchdog"); }
  void feedWatchdog() override { ++watchdogMeals; }
  bool hasNetwork() override { return isConnected; }
  void openLink(const otc::LinkTarget& target) override;
  otc::LinkState linkState() override;
  int readLink(uint8_t* out, size_t capacity) override;
  int writeLink(const uint8_t* bytes, size_t size) override;
  void closeLink() override;
  void beginHash() override { hash_.begin(); }
  void addToHash(const uint8_t* bytes, size_t size) override { hash_.add(bytes, size); }
  void endHash(uint8_t out[32]) override { hash_.end(out); }
  bool isSigned(const uint8_t key[65], const uint8_t hash[32], const uint8_t signature[64]) override;
  bool openDownload(const char* url, const uint8_t certificate[32]) override;
  otc::Fetch readDownload(uint8_t* out, size_t capacity, size_t& size) override;
  void closeDownload() override { isDownloading_ = false; }
  uint32_t programRoom() override { return room; }
  bool beginProgram(uint32_t size) override;
  bool writeProgram(const uint8_t* bytes, size_t size) override;
  bool endProgram() override;
  void dropProgram() override;
  bool selectProgram() override;
  bool confirmProgram() override;
  bool readRunningProgram(uint32_t at, uint8_t* out, size_t size) override;
  void restart() override { log.push_back("restart"); }
  void returnToOldProgram() override { log.push_back("return"); }
  otc::Stored readRecord(uint8_t which, uint8_t* out, size_t size) override;
  bool writeRecord(uint8_t which, const uint8_t* bytes, size_t size) override;
  void describe(otc::Facts& out) override { out = facts; }
  void measure(otc::Health& out) override { out = health; }
  void address(char* out, size_t capacity) override;
  void pinName(uint8_t pin, char* out, size_t capacity) override;
  int readLevel(uint8_t pin) override;
  void writeLevel(uint8_t pin, bool level) override { written.push_back({pin, level}); }
  bool readAnalog(uint8_t pin, double& value) override;
  const char* analogUnit(uint8_t) override { return "mV"; }

 private:
  Sha256 hash_;
  uint32_t chance_ = 12345;
  Download download_;
  size_t downloaded_ = 0;
  uint32_t pieceAt_ = 0;
  size_t announced_ = 0;
  bool isDownloading_ = false;
};

std::string hexOf(const uint8_t* bytes, size_t size);
std::string base64(const std::vector<uint8_t>& bytes);
// A program file whose head says what the arguments say.
std::string programFile(int chip, int lowest, int highest, const std::string& elf, size_t size);
