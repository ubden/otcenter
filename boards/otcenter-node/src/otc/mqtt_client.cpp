#include "mqtt_client.h"

#include <cstring>

namespace otc {

namespace {

constexpr uint64_t kOpenTime = 30000;
constexpr uint64_t kAnswerTime = 10000;
// Waiting bytes that nobody takes for this long mean a dead connection.
constexpr uint64_t kStuckTime = 20000;
constexpr uint64_t kPingAfter = MqttClient::kKeepAliveSeconds * 1000u / 2;
constexpr uint32_t kFirstPause = 1000;
constexpr uint32_t kLongestPause = 30000;
// Only a connection that has held this long makes the pauses short again. Two boards with the
// same name throw each other out, and would otherwise do so without a pause.
constexpr uint64_t kSteadyTime = 30000;
constexpr size_t kReadBudget = 2048;

// Two bytes of length are enough for every message that the library writes.
constexpr size_t kLengthSize = 2;
static_assert(kMessageLimit + 128 < 1u << 14, "the length of a message needs two bytes");

}  // namespace

void MqttClient::enter(State state, uint64_t now) {
  state_ = state;
  since_ = now;
}

void MqttClient::drop(uint64_t now, MqttTrouble trouble) {
  const bool wasSteady = state_ == State::Online && now - since_ >= kSteadyTime;
  board_.closeLink();
  trouble_ = trouble;
  outSize_ = offered_ = 0;
  pause_ = wasSteady || pause_ == 0 ? kFirstPause : pause_ * 2;
  if (pause_ > kLongestPause) pause_ = kLongestPause;
  // A plant full of boards must not come back in the same moment.
  uint32_t chance = 0;
  board_.random(reinterpret_cast<uint8_t*>(&chance), sizeof chance);
  retryAt_ = now + pause_ / 2 + chance % (pause_ / 2 + 1);
  enter(State::Down, now);
}

void MqttClient::leave(uint64_t now) {
  if (state_ == State::Online && freeSize() >= 2) {
    put(0xE0);
    put(0);
    flush(now);
  }
  board_.closeLink();
  outSize_ = offered_ = 0;
  enter(State::Down, now);
}

void MqttClient::open(uint64_t now) {
  if (now < retryAt_) return;
  reader_.reset();
  outSize_ = offered_ = 0;
  isPinging_ = false;
  enter(State::Opening, now);
  board_.openLink(account_.broker);
}

bool MqttClient::isTooSlow(uint64_t now) const {
  if (outSize_ > 0 && now - movedAt_ >= kStuckTime) return true;
  if (state_ != State::Online) return now - since_ >= kAnswerTime;
  if (!isPinging_) return false;
  // A long message on a slow line may keep the answer waiting.
  const uint64_t last = heardAt_ > pingAt_ ? heardAt_ : pingAt_;
  return now - last >= kAnswerTime;
}

void MqttClient::poll(uint64_t now, MqttListener& listener) {
  if (!board_.hasNetwork()) {
    if (state_ != State::Down) drop(now, MqttTrouble::NoNetwork);
    trouble_ = MqttTrouble::NoNetwork;
    return;
  }
  if (state_ == State::Down) open(now);
  if (state_ == State::Down) return;
  const LinkState link = board_.linkState();
  if (state_ == State::Opening) {
    if (link == LinkState::Closed || now - since_ >= kOpenTime) {
      drop(now, MqttTrouble::Unreachable);
    }
    if (link != LinkState::Open || state_ == State::Down) return;
    heardAt_ = spokeAt_ = movedAt_ = now;
    enter(State::Greeting, now);
    sayHello();
  }
  flush(now);
  if (state_ == State::Down) return;
  readSome(now, listener);
  if (state_ == State::Down) return;
  if (isTooSlow(now)) {
    drop(now, state_ == State::Online ? MqttTrouble::Lost : MqttTrouble::NoAnswer);
    return;
  }
  // The broker wants to hear from the board, and the board wants to know that it is heard.
  const bool isQuiet = now - heardAt_ >= kPingAfter || now - spokeAt_ >= kPingAfter;
  if (state_ == State::Online && isQuiet && !isPinging_ && freeSize() >= 2) {
    put(0xC0);
    put(0);
    isPinging_ = true;
    pingAt_ = now;
  }
  flush(now);
}

void MqttClient::flush(uint64_t now) {
  if (state_ == State::Down || state_ == State::Opening) return;
  while (outSize_ > 0) {
    const size_t size = offered_ > 0 ? offered_ : (outSize_ < 1024 ? outSize_ : 1024);
    const int taken = board_.writeLink(out_, size);
    if (taken < 0) {
      drop(now, MqttTrouble::Lost);
      return;
    }
    if (taken == 0) {
      offered_ = size;
      return;
    }
    offered_ = 0;
    outSize_ -= static_cast<size_t>(taken);
    memmove(out_, out_ + taken, outSize_);
    spokeAt_ = movedAt_ = now;
  }
  movedAt_ = now;
}

void MqttClient::readSome(uint64_t now, MqttListener& listener) {
  uint8_t chunk[kChunk];
  for (size_t budget = kReadBudget; budget >= kChunk; budget -= kChunk) {
    // Every message of QoS 1 needs four bytes of answer and is itself at least seven long.
    if (freeSize() < kReserve) return;
    const int count = board_.readLink(chunk, kChunk);
    if (count == 0) return;
    if (count < 0) {
      drop(now, state_ == State::Greeting ? MqttTrouble::NoAnswer : MqttTrouble::Lost);
      return;
    }
    heardAt_ = now;
    const uint8_t* at = chunk;
    size_t left = static_cast<size_t>(count);
    while (left > 0) {
      size_t used = 0;
      const MqttReader::Result result = reader_.feed(at, left, used);
      at += used;
      left -= used;
      if (result == MqttReader::Result::Broken) {
        drop(now, MqttTrouble::NotMqtt);
        return;
      }
      if (result == MqttReader::Result::Packet && !handle(now, listener)) return;
    }
  }
}

// False when the connection has ended.
bool MqttClient::handle(uint64_t now, MqttListener& listener) {
  const MqttPacket& packet = reader_.packet();
  const auto end = [&](MqttTrouble trouble) {
    drop(now, trouble);
    return false;
  };
  if ((packet.kind == MqttPacket::Kind::Greeting) != (state_ == State::Greeting)) {
    return end(MqttTrouble::NotMqtt);
  }
  switch (packet.kind) {
    case MqttPacket::Kind::Greeting:
      if (packet.code != 0) return end(MqttTrouble::Refused);
      enter(State::Subscribing, now);
      subscribe();
      return true;
    case MqttPacket::Kind::Subscribed:
      if (state_ != State::Subscribing || packet.id != subscription_) {
        return end(MqttTrouble::NotMqtt);
      }
      // Without its commands the board can still be watched.
      trouble_ = packet.code == 0x80 ? MqttTrouble::NotSubscribed : MqttTrouble::None;
      ++session_;
      enter(State::Online, now);
      return true;
    case MqttPacket::Kind::Message:
      if (packet.qos > 0) {
        put(0x40);
        put(2);
        put(static_cast<uint8_t>(packet.id >> 8));
        put(static_cast<uint8_t>(packet.id));
      }
      if (!packet.isSkipped) listener.onMessage(packet);
      return state_ != State::Down;
    case MqttPacket::Kind::Acknowledgement:
      listener.onAcknowledged(packet.id);
      return state_ != State::Down;
    case MqttPacket::Kind::Pong:
      isPinging_ = false;
      return true;
  }
  return true;
}

void MqttClient::putField(std::string_view text) {
  put(static_cast<uint8_t>(text.size() >> 8));
  put(static_cast<uint8_t>(text.size()));
  memcpy(out_ + outSize_, text.data(), text.size());
  outSize_ += text.size();
}

void MqttClient::sayHello() {
  const auto length = [](const char* text) { return text ? strlen(text) + 2 : 0; };
  const size_t size = 10 + length(account_.client) + length(account_.willTopic) +
                      length(account_.willText) + length(account_.user) + length(account_.password);
  uint8_t flags = 0x02 | 0x04 | 1 << 3 | 0x20;  // Clean session; a kept will with QoS 1.
  if (account_.user) flags |= 0x80;
  if (account_.password) flags |= 0x40;
  put(0x10);
  // The node keeps all these texts short, so two bytes are enough here as well.
  if (size >= 128) put(static_cast<uint8_t>(size | 0x80));
  put(static_cast<uint8_t>(size >= 128 ? size >> 7 : size));
  putField("MQTT");
  put(4);
  put(flags);
  put(0);
  put(kKeepAliveSeconds);
  putField(account_.client);
  putField(account_.willTopic);
  putField(account_.willText);
  if (account_.user) putField(account_.user);
  if (account_.password) putField(account_.password);
}

void MqttClient::subscribe() {
  subscription_ = newId();
  put(0x82);
  put(static_cast<uint8_t>(strlen(account_.filter) + 5));
  put(static_cast<uint8_t>(subscription_ >> 8));
  put(static_cast<uint8_t>(subscription_));
  putField(account_.filter);
  put(1);
}

uint16_t MqttClient::newId() {
  if (++lastId_ == 0) lastId_ = 1;
  return lastId_;
}

// The text is written directly to its place, behind a header with a length of two bytes.
JsonWriter MqttClient::beginPublish(std::string_view topic, uint8_t qos) {
  const size_t start = 1 + kLengthSize + 2 + topic.size() + (qos > 0 ? 2 : 0);
  if (state_ != State::Online || freeSize() < start + kReserve) return JsonWriter(nullptr, 0);
  size_t room = freeSize() - start - kReserve;
  if (room > kMessageLimit) room = kMessageLimit;
  return JsonWriter(reinterpret_cast<char*>(out_ + outSize_ + start), room);
}

bool MqttClient::endPublish(std::string_view topic, uint8_t qos, bool isKept, uint16_t& id,
                            const JsonWriter& json) {
  if (state_ != State::Online || !json.fits() || json.size() == 0) return false;
  const bool isRepetition = qos > 0 && id != 0;
  if (qos > 0 && id == 0) id = newId();
  const size_t start = 1 + kLengthSize + 2 + topic.size() + (qos > 0 ? 2 : 0);
  const size_t length = start - 1 - kLengthSize + json.size();
  if (length < 128) {
    uint8_t* text = out_ + outSize_ + start;
    memmove(text - 1, text, json.size());
  }
  put(static_cast<uint8_t>(0x30 | (isRepetition ? 8 : 0) | qos << 1 | (isKept ? 1 : 0)));
  if (length >= 128) put(static_cast<uint8_t>(length | 0x80));
  put(static_cast<uint8_t>(length >= 128 ? length >> 7 : length));
  putField(topic);
  if (qos > 0) {
    put(static_cast<uint8_t>(id >> 8));
    put(static_cast<uint8_t>(id));
  }
  outSize_ += json.size();
  return true;
}

}  // namespace otc
