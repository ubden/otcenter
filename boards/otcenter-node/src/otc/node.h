// A board that OTCenter can see: the interface for the person who writes the program.
//
//   node.input(4, "Kapı");
//   node.output(25, "Vana");
//   node.safeState([] { node.write(25, LOW); });
//   node.begin(config);
//   ... and in loop(): node.loop();
//
// Emergency stops and everything that must also work without a network belong into the program
// or into the wiring, never into this connection.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

#include "board.h"
#include "sizes.h"
#include "loader.h"
#include "job_memory.h"
#include "mqtt_client.h"
#include "pins.h"

namespace otc {

// All texts must live as long as the node; use constants. begin() looks at them once.
struct Config {
  // The name that OTCenter gives to the board: 1 to 32 lower case letters, digits or '-'.
  // It is also the user name for the broker.
  const char* name = nullptr;
  // Up to 64 characters.
  const char* password = nullptr;
  // Name or address of the MQTT broker.
  const char* broker = nullptr;
  uint16_t port = 8883;
  // SHA-256 of the broker's certificate, 64 hexadecimal digits. Null: without encryption; then
  // everybody in the network can read the password.
  const char* brokerCertificate = nullptr;
  // From OTCenter: the public key for load jobs, 130 hexadecimal digits, and the SHA-256 of its
  // certificate, 64 digits. Without both the board refuses every load.
  const char* loadKey = nullptr;
  const char* loadCertificate = nullptr;
  // What OTCenter shows as the program; null: as it stands in the program file.
  const char* project = nullptr;
  const char* version = nullptr;
};

// The times of the contract. Only tests use others.
struct Pace {
  uint32_t health = 60000;
  uint32_t report = 60000;
  uint32_t trial = 180000;
};

class Node : private MqttListener {
 public:
  explicit Node(Board& board, const Pace& pace = Pace());
  Node(const Node&) = delete;
  Node& operator=(const Node&) = delete;

  // --- What OTCenter should see. The pins themselves are set up by the program, with pinMode()
  // as always. False when the pin cannot be added; problem() says why. Less than a millisecond.

  bool input(uint8_t pin, const char* name = "");
  // Its value is what write() has written last.
  bool output(uint8_t pin, const char* name = "");
  bool analog(uint8_t pin, const char* name = "");
  // A pin that does something else, for example "I2C SDA". Has no value.
  bool used(uint8_t pin, const char* function);
  // A pin of an expander chip, for example "mcp1.3", or an own measured value. With a unit it is
  // analog, without one it is 0 or 1. The program tells its value with tell().
  bool external(const char* address, Direction direction, const char* name = "",
                const char* unit = nullptr);

  // --- During the program. Less than a millisecond.

  // Sets an output that output() has named. False, and nothing is written, for any other pin.
  bool write(uint8_t pin, bool level);
  bool tell(const char* address, double value);
  // The value is not known, for example because the expander does not answer.
  bool tellNothing(const char* address);
  // Is called before a restart that OTCenter has ordered or that ends a trial. It brings all
  // outputs into the state that is safe for the machine and must not wait for anything.
  void safeState(void (*function)()) { safeState_ = function; }

  // --- The connection.

  // Call it at the end of setup(), but do not wait for the network before. False when something
  // in the configuration is wrong; problem() says what. Up to 200 ms; on an ESP8266 up to 3
  // seconds, because it calculates the hash of the program.
  bool begin(const Config& config);
  // Call it all the time. Usually less than 2 ms. Exceptions:
  // - while a program is loaded: up to 100 ms;
  // - the check of a signature (load, restart, confirm) and the end of a download: up to 2
  //   seconds, once each; after a check in vain the next one has to wait ten times as long;
  // - while a connection with TLS is made: a few calls with tenths of a second each, on an
  //   ESP8266 with up to some seconds, together up to 15;
  // - the last call before a restart: up to 5 seconds. It does not return.
  // If it is not called for about 30 seconds, the watchdog restarts the board.
  void loop();

  bool isOnline() const { return client_.isOnline(); }
  // The program is no longer on trial.
  bool isConfirmed() const { return !facts_.onTrial; }
  // Why something does not work, in English, for the serial monitor; empty when all is well.
  const char* problem() const;

 private:
  static constexpr size_t kReplies = 6;
  static constexpr size_t kTopicSize = 48;
  static constexpr size_t kMaxPassword = 64;

  // A message with QoS 1 that the broker has to confirm.
  struct Watched {
    uint16_t id = 0;
    bool isSent = false;
    bool isRepeated = false;
    uint64_t sentAt = 0;
  };
  struct PendingReply {
    bool isUsed = false;
    uint32_t order = 0;
    Reply reply;
    Watched mail;
  };
  enum class Restart : uint8_t { None, NewProgram, OldProgram };

  void onMessage(const MqttPacket& message) override;
  void onAcknowledged(uint16_t id) override;
  void onPins(const MqttPacket& message);
  void onLoad(const MqttPacket& message);
  void onRestart(const MqttPacket& message);
  void onConfirm(const MqttPacket& message);

  bool add(const PinList::Pin& pin);
  bool addOwn(uint8_t pin, PinList::Pin& description);
  bool readConfig(const Config& config);
  void findOwnHash();
  bool hashOwnProgram(bool isModeGiven, uint8_t mode);
  void judgeLastLoad();

  uint64_t now();
  void greet();
  void send(uint64_t now);
  bool sendReplies(uint64_t now);
  bool sendStatus(uint64_t now);
  bool sendHealth(uint64_t now);
  void sendPins(uint64_t now);
  bool sendReport(bool isFull);
  bool mustSend(Watched& mail, uint64_t now);
  bool hasReplyRoom() const;
  void answer(const Reply& reply);
  bool hasOpenReplies() const;
  void restart(Restart kind);
  void waitUntilSent(uint32_t milliseconds);
  bool topic(char (&out)[kTopicSize], const char* tail) const;

  Board& board_;
  const Pace pace_;
  Memory memory_;
  Loader loader_;
  MqttClient client_;
  PinList pins_;
  Facts facts_;

  const char* name_ = "";
  const char* problem_ = "";
  uint8_t brokerCertificate_[kHashSize] = {};
  char willTopic_[kTopicSize] = "";
  char filter_[kTopicSize] = "";
  void (*safeState_)() = nullptr;

  bool isRunning_ = false;
  bool hasBegun_ = false;
  bool isOver_ = false;       // The restart was ordered; only on a computer does code go on.
  bool hasReturned_ = false;
  Restart wanted_ = Restart::None;
  uint64_t wantedAt_ = 0;

  uint32_t lastTick_ = 0;
  uint64_t time_ = 0;

  uint32_t session_ = 0;
  bool wasOnline_ = false;
  bool isStatusDue_ = false;
  bool hasGreeted_ = false;
  bool isHealthDue_ = false;
  bool isReportDue_ = false;
  uint64_t healthAt_ = 0;
  uint64_t reportAt_ = 0;
  Watched status_;
  Watched health_;
  PendingReply replies_[kReplies];
  uint32_t replyOrder_ = 0;

  uint64_t sequence_ = 0;
  bool isLive_ = false;
  uint64_t liveUntil_ = 0;
  uint32_t liveEvery_ = 0;
  uint64_t changesAt_ = 0;    // Earliest time for the next report of changes.
};

}  // namespace otc
