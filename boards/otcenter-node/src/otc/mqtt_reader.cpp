#include "mqtt_reader.h"

#include <cstring>

namespace otc {

namespace {

// First bytes of the packets that a broker may send. The low half of PUBLISH holds flags.
constexpr uint8_t kGreeting = 0x20;
constexpr uint8_t kMessage = 0x30;
constexpr uint8_t kAcknowledgement = 0x40;
constexpr uint8_t kSubscribed = 0x90;
constexpr uint8_t kPong = 0xD0;

}  // namespace

void MqttReader::reset() {
  part_ = Part::Header;
  packet_ = MqttPacket();
}

MqttReader::Result MqttReader::broken() {
  part_ = Part::Broken;
  return Result::Broken;
}

// The length is known. False when it does not suit the kind of packet.
bool MqttReader::beginBody() {
  count_ = 0;
  if ((header_ & 0xF0) == kMessage) {
    const uint8_t qos = header_ >> 1 & 3;
    // The library subscribes with QoS 1, so 2 cannot come; 3 does not exist.
    if (qos > 1 || left_ < 2u + 2u * qos) return false;
    packet_.kind = MqttPacket::Kind::Message;
    packet_.qos = qos;
    packet_.isRetained = header_ & 1;
    topicSize_ = topicRead_ = 0;
    part_ = Part::TopicSize;
    return true;
  }
  part_ = Part::Body;
  switch (header_) {
    case kGreeting:
      packet_.kind = MqttPacket::Kind::Greeting;
      return left_ == 2;
    case kAcknowledgement:
      packet_.kind = MqttPacket::Kind::Acknowledgement;
      return left_ == 2;
    case kSubscribed:
      // One answer, because the library subscribes to one filter.
      packet_.kind = MqttPacket::Kind::Subscribed;
      return left_ == 3;
    case kPong:
      packet_.kind = MqttPacket::Kind::Pong;
      return left_ == 0;
    default:
      return false;
  }
}

bool MqttReader::takeBody(uint8_t byte) {
  switch (part_) {
    case Part::Body:
      body_[count_++] = byte;
      return true;
    case Part::TopicSize:
      topicSize_ = static_cast<uint16_t>(topicSize_ << 8 | byte);
      if (++count_ < 2) return true;
      count_ = 0;
      // The topic must leave room for the packet id.
      if (left_ < topicSize_ + 2u * packet_.qos || topicSize_ == 0) return false;
      packet_.isSkipped = topicSize_ > kMaxTopic;
      part_ = Part::Topic;
      return true;
    case Part::Topic:
      if (topicRead_ < kMaxTopic) topic_[topicRead_] = static_cast<char>(byte);
      if (++topicRead_ < topicSize_) return true;
      part_ = packet_.qos > 0 ? Part::Id : Part::Text;
      return true;
    case Part::Id:
      packet_.id = static_cast<uint16_t>(packet_.id << 8 | byte);
      if (++count_ < 2) return true;
      part_ = Part::Text;
      return packet_.id != 0;
    default:
      return false;
  }
}

// Everything has come.
bool MqttReader::endOfBody() {
  const auto number = [this](int at) { return static_cast<uint16_t>(body_[at] << 8 | body_[at + 1]); };
  switch (packet_.kind) {
    case MqttPacket::Kind::Greeting:
      // A clean session is never one that was there before.
      packet_.code = body_[1];
      return body_[0] == 0;
    case MqttPacket::Kind::Acknowledgement:
      packet_.id = number(0);
      // The library never sends 0, and inside it 0 means "not sent yet".
      return packet_.id != 0;
    case MqttPacket::Kind::Subscribed:
      packet_.id = number(0);
      packet_.code = body_[2];
      return packet_.code <= 2 || packet_.code == 0x80;
    case MqttPacket::Kind::Message:
      if (!packet_.isSkipped) {
        packet_.topic = std::string_view(topic_, topicSize_);
        packet_.text = text_;
      }
      return true;
    case MqttPacket::Kind::Pong:
      return true;
  }
  return false;
}

MqttReader::Result MqttReader::feed(const uint8_t* bytes, size_t size, size_t& used) {
  used = 0;
  if (part_ == Part::Broken) return Result::Broken;
  while (used < size) {
    if (part_ == Part::Header) {
      packet_ = MqttPacket();
      header_ = bytes[used++];
      left_ = 0;
      count_ = 0;
      part_ = Part::Length;
      continue;
    }
    if (part_ == Part::Length) {
      const uint8_t byte = bytes[used++];
      left_ |= static_cast<uint32_t>(byte & 0x7F) << (7 * count_);
      if (byte & 0x80) {
        if (++count_ == 4) return broken();
        continue;
      }
      if (!beginBody()) return broken();
    } else if (part_ == Part::Text) {
      const size_t here = size - used < left_ ? size - used : left_;
      if (packet_.size + here > kMessageLimit) packet_.isSkipped = true;
      if (!packet_.isSkipped) {
        memcpy(text_ + packet_.size, bytes + used, here);
        packet_.size += here;
      }
      used += here;
      left_ -= static_cast<uint32_t>(here);
    } else {
      --left_;
      if (!takeBody(bytes[used++])) return broken();
    }
    if (left_ > 0) continue;
    if (!endOfBody()) return broken();
    part_ = Part::Header;
    return Result::Packet;
  }
  return Result::NeedsMore;
}

}  // namespace otc
