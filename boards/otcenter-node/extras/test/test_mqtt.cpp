// The packets and the connection.
#include <cstring>
#include <string>

#include "check.h"
#include "fake_board.h"
#include "otc/mqtt_client.h"

using namespace otc;

namespace {

struct Heard final : MqttListener {
  std::vector<std::string> messages;
  std::vector<uint16_t> ids;
  bool lastWasKept = false;
  void onMessage(const MqttPacket& m) override {
    messages.push_back(std::string(m.topic) + " " + std::string(m.text, m.size));
    lastWasKept = m.isRetained;
  }
  void onAcknowledged(uint16_t id) override { ids.push_back(id); }
};

struct Line {
  FakeBoard board;
  Heard heard;
  MqttClient client{board};
  uint64_t now = 5000;

  Line() {
    MqttAccount account;
    account.broker.host = "broker";
    account.broker.port = 1883;
    account.client = account.user = "dolum-1";
    account.password = "geheim";
    account.willTopic = "otc/v1/dolum-1/status";
    account.willText = "{\"v\":1,\"online\":false}";
    account.filter = "otc/v1/dolum-1/cmd/#";
    client.begin(account);
  }
  void run(uint64_t milliseconds, uint64_t step = 10) {
    for (uint64_t end = now + milliseconds; now < end; now += step) client.poll(now, heard);
  }
  bool publish(int qos, uint16_t& id, const std::string& text = "x") {
    return client.publish("otc/v1/dolum-1/health", static_cast<uint8_t>(qos), true, id,
                          [&](JsonWriter& json) { json.text("t", text); });
  }
};

MqttReader& reader() {
  static MqttReader r;
  r.reset();
  return r;
}

MqttReader::Result feed(MqttReader& r, const std::string& bytes, size_t atOnce = 100000) {
  MqttReader::Result result = MqttReader::Result::NeedsMore;
  for (size_t at = 0; at < bytes.size();) {
    const size_t size = bytes.size() - at < atOnce ? bytes.size() - at : atOnce;
    size_t used = 0;
    result = r.feed(reinterpret_cast<const uint8_t*>(bytes.data()) + at, size, used);
    if (result != MqttReader::Result::NeedsMore) return at + used == bytes.size() ? result : MqttReader::Result::Broken;
    at += used;
  }
  return result;
}

}  // namespace

TEST(packets_come_in_any_portions) {
  const std::string body = FakeBroker::field("a/b") + std::string("\x01\x02", 2) + std::string(300, 'x');
  const std::string packet = FakeBroker::packet(0x33, body);
  for (size_t atOnce : {1, 2, 3, 7, 1000}) {
    MqttReader& r = reader();
    CHECK(feed(r, packet, atOnce) == MqttReader::Result::Packet);
    const MqttPacket& p = r.packet();
    CHECK(p.topic == "a/b" && p.id == 0x0102 && p.qos == 1 && p.isRetained && p.size == 300);
  }
  for (size_t size = 0; size < packet.size(); ++size) {
    CHECK(feed(reader(), packet.substr(0, size)) == MqttReader::Result::NeedsMore);
  }
}

TEST(lengths_that_lie) {
  using R = MqttReader::Result;
  CHECK(feed(reader(), std::string("\x30\xFF\xFF\xFF\xFF\x01", 6)) == R::Broken);
  CHECK(feed(reader(), std::string("\x30\x80\x80\x80\x80", 5)) == R::Broken);
  CHECK(feed(reader(), std::string("\x30\x03\x00\x05", 4)) == R::Broken);      // Topic behind the end.
  CHECK(feed(reader(), std::string("\x32\x05\x00\x02", 4)) == R::Broken);      // No room for the id.
  CHECK(feed(reader(), std::string("\x30\x01", 2)) == R::Broken);
  CHECK(feed(reader(), std::string("\x30\x00", 2)) == R::Broken);
  CHECK(feed(reader(), std::string("\x30\x03\x00\x00", 4)) == R::Broken);      // Without a topic.
  CHECK(feed(reader(), std::string("\x32\x05\x00\x01x\x00\x00", 7)) == R::Broken);  // Id 0.
  CHECK(feed(reader(), std::string("\x40\x02\x00\x00", 4)) == R::Broken);
  for (const char* wrong : {"\x20\x03", "\x20\x01", "\x40\x03", "\x90\x02", "\x90\x04", "\xD0\x01"}) {
    CHECK(feed(reader(), wrong) == R::Broken);
  }
  // What only a client may send, wrong flags, QoS 2 and 3.
  for (int first : {0x00, 0x10, 0x21, 0x34, 0x36, 0x41, 0x50, 0x62, 0x70, 0x82, 0xA2, 0xC0, 0xD1, 0xE0, 0xF0}) {
    const char bytes[] = {static_cast<char>(first), 2};
    CHECK(feed(reader(), std::string(bytes, 2)) == R::Broken);
  }
  // Nothing helps a broken stream but a new connection.
  MqttReader& r = reader();
  feed(r, std::string("\x00\x00", 2));
  CHECK(feed(r, std::string("\xD0\x00", 2)) == R::Broken);
}

TEST(what_is_too_large_is_skipped_and_the_next_message_read) {
  Line l;
  l.run(100);
  CHECK(l.client.isOnline());
  l.board.broker.send("t", std::string(8192, 'a'), 1, false, 7);
  l.board.broker.send("t", std::string(8193, 'b'), 1, false, 8);
  l.board.broker.send("t", std::string(300000, 'c'), 0);
  l.board.broker.send(std::string(5000, 't'), "d", 1, false, 9);
  l.board.broker.send("t", "end", 1, false, 10);
  l.run(3000);
  CHECK(l.heard.messages.size() == 2 && l.heard.messages[0].size() == 8194 && l.heard.messages[1] == "t end");
  CHECK((l.board.broker.confirmed == std::vector<uint16_t>{7, 8, 9, 10}));
  CHECK(l.client.isOnline() && l.board.openings == 1);
}

TEST(the_greeting_says_everything) {
  Line l;
  l.run(100);
  const auto f = FakeBroker::field;
  std::string expected = f("MQTT") + std::string("\x04\xEE\x00\x1E", 4) + f("dolum-1") + f("otc/v1/dolum-1/status") +
                         f("{\"v\":1,\"online\":false}") + f("dolum-1") + f("geheim");
  CHECK(l.board.broker.lastHello == expected);
  CHECK(l.board.broker.subscriptions == 1 && !l.board.broker.isBroken);
}

TEST(byte_by_byte_in_both_directions) {
  Line l;
  l.board.readAtOnce = 1;
  l.board.writeAtOnce = 1;
  l.run(500);
  CHECK(l.client.isOnline());
  uint16_t id = 0;
  CHECK(l.publish(1, id, std::string(200, 'y')) && id != 0);
  l.board.broker.send("t", "hello");
  l.run(100);
  CHECK(l.board.broker.published.size() == 1 && l.board.broker.published[0].text.size() == 206);
  CHECK(l.heard.ids == std::vector<uint16_t>{id} && l.heard.messages.size() == 1);
  CHECK(!l.board.broker.isBroken);
}

TEST(lengths_around_one_byte) {
  Line l;
  l.run(100);
  for (size_t size = 85; size < 110; ++size) {
    uint16_t id = 0;
    CHECK(l.publish(1, id, std::string(size, 'z')));
    l.run(10);
    CHECK(l.board.broker.published.back().text == "\"t\":\"" + std::string(size, 'z') + "\"");
  }
  CHECK(!l.board.broker.isBroken);
}

TEST(a_blocked_connection_gets_the_same_bytes_again) {
  Line l;
  l.run(100);
  l.board.writeAtOnce = 0;
  uint16_t a = 0;
  uint16_t b = 0;
  CHECK(l.publish(1, a, "first"));
  l.run(100);
  CHECK(l.publish(1, b, "second") && a != b);
  l.board.broker.send("t", "needs a confirmation");
  l.run(1000);
  l.board.writeAtOnce = 5;
  l.run(500);
  CHECK(!l.board.isRuleBroken && l.board.broker.published.size() == 2 && l.board.broker.confirmed.size() == 1);
  // And one that stays blocked is given up.
  l.board.writeAtOnce = 0;
  a = 0;
  l.publish(1, a);
  l.run(19000);
  CHECK(l.board.openings == 1);
  l.run(2000);
  CHECK(!l.client.isOnline() && l.client.trouble() == MqttTrouble::Lost);
}

TEST(a_full_buffer_takes_nothing_more_and_loses_nothing) {
  Line l;
  l.run(100);
  l.board.writeAtOnce = 0;
  int sent = 0;
  uint16_t id = 0;
  while (l.publish(1, id, std::string(1000, 'k'))) {
    ++sent;
    id = 0;
  }
  CHECK(sent == 8);
  // Reading stops before the confirmations have no room.
  for (int i = 0; i < 500; ++i) l.board.broker.send("t", "m");
  l.run(1000);
  l.board.writeAtOnce = 100000;
  l.run(1000);
  CHECK(l.board.broker.published.size() == 8 && l.board.broker.confirmed.size() == 500);
  CHECK(l.heard.messages.size() == 500 && !l.board.broker.isBroken);
}

TEST(a_ping_keeps_the_connection) {
  Line l;
  l.run(60000);
  CHECK(l.board.broker.pings >= 3 && l.board.broker.pings <= 5 && l.client.isOnline());
  // The broker talks all the time, but wants to hear something as well.
  const int before = l.board.broker.pings;
  for (int i = 0; i < 60; ++i) {
    l.board.broker.send("t", "chat", 0);
    l.run(1000);
  }
  CHECK(l.board.broker.pings >= before + 3);
  l.board.broker.answersPing = false;
  l.run(27000);
  CHECK(l.board.openings == 2);
}

TEST(a_long_message_is_no_silence) {
  Line l;
  l.run(100);
  l.board.broker.answersPing = false;
  l.board.readAtOnce = 1;
  l.board.broker.send("t", std::string(8000, 'x'), 0);
  // Eight bytes in 40 ms: 40 seconds, longer than the ping would wait.
  while (l.client.isOnline() && l.heard.messages.empty()) {
    l.client.poll(l.now += 40, l.heard);
  }
  CHECK(l.client.isOnline() && l.heard.messages.size() == 1);
}

TEST(pauses_grow_and_differ) {
  Line l;
  l.board.isReachable = false;
  std::vector<uint64_t> times;
  int seen = 0;
  for (int i = 0; i < 30000; ++i) {
    l.run(10);
    if (l.board.openings > seen) {
      seen = l.board.openings;
      times.push_back(l.now);
    }
  }
  CHECK(l.client.trouble() == MqttTrouble::Unreachable);
  CHECK(times.size() > 12 && times.size() < 25);
  bool differs = false;
  for (size_t i = 6; i + 1 < times.size(); ++i) {
    const uint64_t pause = times[i + 1] - times[i];
    CHECK(pause >= 15000 && pause <= 30100);
    differs = differs || pause != times[7] - times[6];
  }
  CHECK(differs && times[1] - times[0] <= 1100);
}

TEST(two_boards_with_one_name_do_not_storm_the_broker) {
  Line l;
  int openings = 0;
  for (int second = 0; second < 300; ++second) {
    l.run(1000);
    // The other board throws this one out as soon as it is there.
    if (l.client.isOnline()) l.board.cut();
  }
  openings = l.board.openings;
  CHECK(openings > 8 && openings < 30);
}

TEST(a_steady_connection_comes_back_soon) {
  Line l;
  l.run(40000);
  l.board.cut();
  l.run(1200);
  CHECK(l.client.isOnline() && l.client.session() == 2);
}

TEST(trouble_in_each_state) {
  {
    Line l;
    l.board.isOpening = true;
    l.run(29000);
    CHECK(l.board.openings == 1);
    l.run(3000);
    CHECK(l.board.openings == 2 && l.client.trouble() == MqttTrouble::Unreachable);
  }
  {
    Line l;
    l.board.broker.answersHello = false;
    l.run(9000);
    CHECK(l.board.openings == 1);
    l.run(2500);
    CHECK(l.board.openings == 2 && l.client.trouble() == MqttTrouble::NoAnswer);
    l.board.cut();
    l.board.broker.answersHello = true;
    l.run(3000);
    CHECK(l.client.isOnline());
  }
  {
    Line l;
    l.board.broker.answersSubscription = false;
    l.run(1000);
    CHECK(!l.client.isOnline() && l.board.broker.subscriptions == 1);
    l.board.cut();
    l.run(3000);
    CHECK(l.board.broker.subscriptions == 2);
  }
  {
    Line l;
    l.board.broker.code = 5;
    l.run(1000);
    CHECK(!l.client.isOnline() && l.client.trouble() == MqttTrouble::Refused);
  }
  {
    Line l;
    l.board.broker.granted = 0x80;
    l.run(1000);
    CHECK(l.client.isOnline() && l.client.trouble() == MqttTrouble::NotSubscribed);
  }
  {
    Line l;
    l.board.isConnected = false;
    l.run(1000);
    CHECK(l.board.openings == 0 && l.client.trouble() == MqttTrouble::NoNetwork);
    l.board.isConnected = true;
    l.run(1000);
    CHECK(l.client.isOnline());
    l.board.isConnected = false;
    l.run(100);
    CHECK(!l.client.isOnline() && !l.board.isOpen);
  }
}

TEST(answers_at_the_wrong_time_end_the_connection) {
  for (const char* bytes : {"\xD0", "\x90", "\x40", "\x30"}) {
    Line l;
    l.board.broker.answersHello = false;
    l.run(100);
    l.board.broker.sendRaw(std::string(bytes) + std::string("\x02\x00\x00", 3));
    l.run(100);
    CHECK(!l.board.isOpen);
  }
  {
    Line l;  // A second greeting.
    l.run(100);
    l.board.broker.sendRaw(std::string("\x20\x02\x00\x00", 4));
    l.run(50);
    CHECK(!l.client.isOnline() && l.client.trouble() == MqttTrouble::NotMqtt);
  }
  {
    Line l;  // The answer to another subscription.
    l.board.broker.answersSubscription = false;
    l.run(100);
    l.board.broker.sendRaw(std::string("\x90\x03\x55\x55\x01", 5));
    l.run(50);
    CHECK(!l.client.isOnline() && l.client.trouble() == MqttTrouble::NotMqtt);
  }
}

TEST(a_goodbye_is_said_once) {
  Line l;
  l.run(100);
  l.client.leave(l.now);
  CHECK(l.board.broker.goodbyes == 1 && !l.board.isOpen);
}
