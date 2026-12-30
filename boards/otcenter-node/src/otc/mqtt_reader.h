// Turns the bytes of a connection into MQTT 3.1.1 packets.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

#include "sizes.h"

namespace otc {

struct MqttPacket {
  enum class Kind : uint8_t { Greeting, Message, Acknowledgement, Subscribed, Pong };
  Kind kind = Kind::Pong;
  uint16_t id = 0;   // Not with Greeting, Pong and messages of QoS 0.
  uint8_t code = 0;  // Answer of the broker with Greeting and Subscribed.
  // Only with Message.
  uint8_t qos = 0;
  bool isRetained = false;
  // Larger than the buffer, or with a topic that cannot be ours. Has no text.
  bool isSkipped = false;
  std::string_view topic;
  char* text = nullptr;  // May be changed until the next call of feed().
  size_t size = 0;
};

class MqttReader {
 public:
  enum class Result : uint8_t { NeedsMore, Packet, Broken };

  void reset();
  // Takes bytes until a packet is complete; `used` says how many. After Broken the connection
  // has to be closed.
  Result feed(const uint8_t* bytes, size_t size, size_t& used);
  const MqttPacket& packet() const { return packet_; }

 private:
  // The longest topic of the contract is "otc/v1/<32>/cmd/restart".
  static constexpr size_t kMaxTopic = 64;
  enum class Part : uint8_t { Header, Length, Body, TopicSize, Topic, Id, Text, Broken };

  Result broken();
  bool beginBody();
  bool endOfBody();
  bool takeBody(uint8_t byte);

  Part part_ = Part::Header;
  uint8_t header_ = 0;
  uint8_t count_ = 0;     // Bytes of the present part.
  uint8_t body_[4] = {};  // Short packets.
  uint32_t left_ = 0;     // Bytes of the packet that have not come yet.
  uint16_t topicSize_ = 0;
  uint16_t topicRead_ = 0;
  MqttPacket packet_;
  char topic_[kMaxTopic];
  char text_[kMessageLimit];
};

}  // namespace otc
