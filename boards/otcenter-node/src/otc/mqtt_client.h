// A small MQTT 3.1.1 client: one subscription, clean sessions, QoS 0 and 1, reconnection.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

#include "board.h"
#include "json_writer.h"
#include "sizes.h"
#include "mqtt_reader.h"

namespace otc {

struct MqttAccount {
  LinkTarget broker;
  // All texts must live as long as the client.
  const char* client = "";
  const char* user = nullptr;  // Null: without a user name.
  const char* password = nullptr;
  const char* willTopic = "";  // Sent with QoS 1 and kept by the broker.
  const char* willText = "";
  const char* filter = "";     // Subscribed with QoS 1.
};

class MqttListener {
 public:
  // The message is already confirmed. Its text may be changed.
  virtual void onMessage(const MqttPacket& message) = 0;
  virtual void onAcknowledged(uint16_t id) = 0;

 protected:
  ~MqttListener() = default;
};

// Why there is no connection, or why the last one ended.
enum class MqttTrouble : uint8_t {
  None,
  NoNetwork,
  Unreachable,
  NoAnswer,
  Refused,       // Wrong name or password.
  NotSubscribed, // Connected, but the account may not listen to its commands.
  NotMqtt,
  Lost,
};

class MqttClient {
 public:
  static constexpr uint16_t kKeepAliveSeconds = 30;

  explicit MqttClient(Board& board) : board_(board) {}

  void begin(const MqttAccount& account) { account_ = account; }

  // Connects, sends what waits, reads at most 2 KB and hands the messages to the listener.
  void poll(uint64_t now, MqttListener& listener);
  // Sends what waits.
  void flush(uint64_t now);

  // The broker has answered the subscription.
  bool isOnline() const { return state_ == State::Online; }
  // Changes with every connection.
  uint32_t session() const { return session_; }
  MqttTrouble trouble() const { return trouble_; }
  bool hasUnsent() const { return outSize_ > 0; }

  // Sends one JSON object. `write` gets a JsonWriter and may be called although nothing is sent
  // in the end. False when there is no room at present; then try again later.
  // With QoS 1 `id` gets the number of the message. If it is not 0 before, the message is a
  // repetition with that number and must have the same text.
  template <class Write>
  bool publish(std::string_view topic, uint8_t qos, bool isKept, uint16_t& id, Write&& write) {
    JsonWriter json = beginPublish(topic, qos);
    write(json);
    return endPublish(topic, qos, isKept, id, json);
  }

  // Ends the connection; the next attempt follows after a pause.
  void drop(uint64_t now, MqttTrouble trouble);
  // Says goodbye, so that the broker does not send the will, and ends the connection.
  void leave(uint64_t now);

 private:
  enum class State : uint8_t { Down, Opening, Greeting, Subscribing, Online };

  // Behind a full message there is still room for the confirmations of what comes in.
  static constexpr size_t kReserve = 192;
  static constexpr size_t kOutSize = kMessageLimit + 128 + kReserve;
  static constexpr size_t kChunk = 256;

  size_t freeSize() const { return kOutSize - outSize_; }
  JsonWriter beginPublish(std::string_view topic, uint8_t qos);
  bool endPublish(std::string_view topic, uint8_t qos, bool isKept, uint16_t& id,
                  const JsonWriter& json);
  void open(uint64_t now);
  void readSome(uint64_t now, MqttListener& listener);
  bool handle(uint64_t now, MqttListener& listener);
  bool isTooSlow(uint64_t now) const;
  void sayHello();
  void subscribe();
  void put(uint8_t byte) { out_[outSize_++] = byte; }
  void putField(std::string_view text);
  uint16_t newId();
  void enter(State state, uint64_t now);

  Board& board_;
  MqttAccount account_;
  MqttReader reader_;
  State state_ = State::Down;
  MqttTrouble trouble_ = MqttTrouble::None;
  uint32_t session_ = 0;
  uint16_t lastId_ = 0;
  uint16_t subscription_ = 0;

  uint64_t since_ = 0;     // Beginning of the present state.
  uint64_t heardAt_ = 0;
  uint64_t spokeAt_ = 0;
  uint64_t movedAt_ = 0;   // Last time that waiting bytes went out, or that none waited.
  uint64_t pingAt_ = 0;
  bool isPinging_ = false;
  uint64_t retryAt_ = 0;
  uint32_t pause_ = 0;

  size_t outSize_ = 0;
  size_t offered_ = 0;     // Bytes that the connection must be offered again unchanged.
  uint8_t out_[kOutSize];
};

}  // namespace otc
