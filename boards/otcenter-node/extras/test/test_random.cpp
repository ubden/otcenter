// Random input: nothing may crash, hang or write behind its buffer. The run
// with the address sanitizer watches the last point. The seeds are fixed, so a failure comes again;
// another number in OTC_SEED gives other ones.
#include <cstdlib>
#include <cstring>
#include <memory>
#include <string>

#include "check.h"
#include "fake_board.h"
#include "otc/json_reader.h"
#include "otc/mqtt_reader.h"

using namespace otc;

namespace {

struct Chance {
  uint64_t state;
  uint32_t next() {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    return static_cast<uint32_t>(state >> 16);
  }
  uint32_t below(uint32_t limit) { return next() % limit; }
};

uint64_t seeded(uint64_t seed) {
  char number[21] = "";
  size_t size = 0;
  getenv_s(&size, number, "OTC_SEED");
  const uint64_t other = strtoull(number, nullptr, 10);
  // The state must not become 0.
  const uint64_t state = seed ^ other * 0xD1B54A32D192ED03ull;
  return state != 0 ? state : 1;
}

std::string damage(std::string text, Chance& chance) {
  for (uint32_t i = 1 + chance.below(4); i > 0 && !text.empty(); --i) {
    const size_t at = chance.below(static_cast<uint32_t>(text.size()));
    constexpr char kUseful[] = "{}[]\",:\\u0-1e.dD8 \x00\xFF\xC4\xB1";
    switch (chance.below(5)) {
      case 0:
        text[at] = static_cast<char>(chance.next());
        break;
      case 1:
        text.erase(at, 1 + chance.below(8));
        break;
      case 2:
        text.insert(at, 1, kUseful[chance.below(sizeof kUseful - 1)]);
        break;
      case 3:
        text.insert(at, text.substr(chance.below(static_cast<uint32_t>(text.size())), chance.below(20)));
        break;
      default:
        text[at] = kUseful[chance.below(sizeof kUseful - 1)];
        break;
    }
  }
  return text;
}

// The second opinion on JSON: recursive and slow, straight from the grammar of RFC 8259.
struct Judge {
  const std::string& s;
  size_t at = 0;
  int depth = 0;

  char now() const { return at < s.size() ? s[at] : '\x01'; }
  void space() {
    while (at < s.size() && (s[at] == ' ' || s[at] == '\t' || s[at] == '\n' || s[at] == '\r')) ++at;
  }
  bool word(const char* w) {
    const size_t n = strlen(w);
    if (s.compare(at, n, w) != 0) return false;
    at += n;
    return true;
  }
  int hex() {
    int value = 0;
    for (int i = 0; i < 4; ++i, ++at) {
      const char c = now();
      if (c >= '0' && c <= '9') value = value * 16 + c - '0';
      else if (c >= 'a' && c <= 'f') value = value * 16 + c - 'a' + 10;
      else if (c >= 'A' && c <= 'F') value = value * 16 + c - 'A' + 10;
      else return -1;
    }
    return value;
  }
  bool utf8() {
    const auto byte = [&](size_t i) { return at + i < s.size() ? static_cast<uint8_t>(s[at + i]) : 0; };
    uint32_t code = byte(0);
    size_t n = 1;
    if (code >= 0xF0 && code < 0xF8) { code &= 7; n = 4; }
    else if (code >= 0xE0 && code < 0xF0) { code &= 15; n = 3; }
    else if (code >= 0xC0 && code < 0xE0) { code &= 31; n = 2; }
    else if (code >= 0x80) return false;
    for (size_t i = 1; i < n; ++i) {
      if ((byte(i) & 0xC0) != 0x80) return false;
      code = code << 6 | (byte(i) & 0x3Fu);
    }
    constexpr uint32_t kLeast[] = {0, 0x20, 0x80, 0x800, 0x10000};
    if (code < kLeast[n] || code > 0x10FFFF || (code >= 0xD800 && code < 0xE000)) return false;
    at += n;
    return true;
  }
  bool text() {
    if (now() != '"') return false;
    ++at;
    while (at < s.size()) {
      if (s[at] == '"') return ++at, true;
      if (s[at] != '\\') {
        if (!utf8()) return false;
        continue;
      }
      ++at;
      const char c = now();
      ++at;
      if (c == 'u') {
        const int high = hex();
        if (high < 0 || (high >= 0xDC00 && high < 0xE000)) return false;
        if (high >= 0xD800 && high < 0xDC00) {
          if (!word("\\u")) return false;
          const int low = hex();
          if (low < 0xDC00 || low > 0xDFFF) return false;
        }
      } else if (c == '\0' || !strchr("\"\\/bfnrt", c)) {
        return false;
      }
    }
    return false;
  }
  bool digits() {
    const size_t start = at;
    while (now() >= '0' && now() <= '9') ++at;
    return at > start;
  }
  bool number() {
    if (now() == '-') ++at;
    if (now() == '0') ++at;
    else if (!digits()) return false;
    if (now() == '.' && (++at, !digits())) return false;
    if (now() == 'e' || now() == 'E') {
      ++at;
      if (now() == '+' || now() == '-') ++at;
      return digits();
    }
    return true;
  }
  bool list(char close, bool isObject) {
    ++at;
    // The object itself and 16 levels in it.
    if (++depth > 17) return false;
    space();
    if (now() == close) return ++at, --depth, true;
    for (;;) {
      space();
      if (isObject) {
        if (!text()) return false;
        space();
        if (now() != ':') return false;
        ++at;
      }
      if (!value()) return false;
      space();
      if (now() == close) return ++at, --depth, true;
      if (now() != ',') return false;
      ++at;
    }
  }
  bool value() {
    space();
    switch (now()) {
      case '{': return list('}', true);
      case '[': return list(']', false);
      case '"': return text();
      case 't': return word("true");
      case 'f': return word("false");
      case 'n': return word("null");
      default: return number();
    }
  }
  bool isObject() {
    space();
    if (now() != '{' || !value()) return false;
    space();
    return at == s.size();
  }
};

}  // namespace

TEST(random_json_gets_the_same_verdict_twice) {
  Chance chance{seeded(0x0123456789ABCDEFull)};
  const std::string seeds[] = {
      R"({"v":1,"id":"7f3a","every_ms":1000,"for_s":20})",
      R"({"v":1,"id":"b21c","job":"{\"device\":\"dolum-1\",\"n\":42}","sig":"MAYCAQECAQE="})",
      R"({"a":[1,-2.5e+3,true,false,null,{"b":{"c":[[],{}]}}],"d":"\u0131\ud83d\ude00\n Kapı €"})",
      R"( { "x" : [ [ [ [ [ [ [ [ [ [ [ [ [ [ [ 0 ] ] ] ] ] ] ] ] ] ] ] ] ] ] ] } )",
  };
  int right = 0;
  constexpr int kRounds = 400000;
  for (int i = 0; i < kRounds; ++i) {
    const std::string text = damage(seeds[chance.below(4)], chance);
    // An own block of memory, so that the sanitizer sees every byte too far.
    std::unique_ptr<char[]> copy(new char[text.size() + 1]);
    memcpy(copy.get(), text.data(), text.size());
    copy[text.size()] = '"';
    JsonReader json(copy.get(), text.size());
    std::string_view name;
    while (json.nextField(name)) json.skipValue();
    const bool mine = json.isComplete();
    const bool other = Judge{text}.isObject();
    if (mine != other) {
      printf("  round %d, %d and %d: %s\n", i, mine, other, text.c_str());
      CHECK(false);
      return;
    }
    right += mine;
  }
  CHECK(right > kRounds / 100 && right < kRounds / 2);
}

TEST(random_packets_do_no_harm) {
  Chance chance{seeded(0xFEDCBA9876543210ull)};
  static MqttReader reader;
  int packets = 0;
  int broken = 0;
  for (int i = 0; i < 60000; ++i) {
    reader.reset();
    std::string stream;
    for (uint32_t n = 1 + chance.below(4); n > 0; --n) {
      const std::string text(chance.below(chance.below(20) == 0 ? 9000 : 100), 'x');
      const uint8_t qos = static_cast<uint8_t>(chance.below(2));
      stream += FakeBroker::packet(static_cast<uint8_t>(0x30 | qos << 1),
                                   FakeBroker::field(std::string(1 + chance.below(80), 't')) + (qos ? "id" : "") + text);
      if (chance.below(3) == 0) stream += std::string("\xD0\x00\x40\x02\x01\x02", 6);
    }
    if (chance.below(4) != 0) stream = damage(stream.substr(0, 20 + chance.below(9000)), chance);
    for (size_t at = 0; at < stream.size();) {
      const size_t size = 1 + chance.below(300);
      const size_t here = size < stream.size() - at ? size : stream.size() - at;
      size_t used = 0;
      const MqttReader::Result result = reader.feed(reinterpret_cast<const uint8_t*>(stream.data()) + at, here, used);
      at += used;
      if (result == MqttReader::Result::Broken) {
        ++broken;
        break;
      }
      if (result == MqttReader::Result::NeedsMore && used != here) CHECK(false);
      if (result != MqttReader::Result::Packet) continue;
      ++packets;
      const MqttPacket& p = reader.packet();
      if (p.kind == MqttPacket::Kind::Message && !p.isSkipped) {
        CHECK(p.size <= kMessageLimit && !p.topic.empty() && p.topic.size() <= 64);
        // The listener may write here.
        if (p.size > 0) memset(p.text, 0, p.size);
      }
    }
  }
  CHECK(packets > 50000 && broken > 1000);
}

TEST(a_random_life) {
  // The node as a whole: lost connections, damaged commands, blocked and slow lines.
  for (uint64_t seed = 1; seed <= 30; ++seed) {
    Chance chance{seeded(seed * 0x9E3779B97F4A7C15ull)};
    FakeBoard board;
    Node node(board);
    node.input(4, "Kapı");
    Config config;
    config.name = "dolum-1";
    config.broker = "b";
    CHECK(node.begin(config));
    const std::string commands[] = {
        R"({"v":1,"id":"7f3a","every_ms":200,"for_s":60})",
        R"({"v":1,"id":"b21c","job":"{\"device\":\"dolum-1\"}","sig":"MAYCAQECAQE="})",
        R"({"v":1,"id":"c03d","load":"b21c","sig":"MAYCAQECAQE="})",
        R"({"v":1,"id":"d0","elf":")" + std::string(64, '3') + R"(","sig":"MAYCAQECAQE="})",
    };
    const char* names[] = {"pins", "load", "restart", "confirm"};
    for (int i = 0; i < 20000; ++i) {
      board.levels[4] = static_cast<int>(chance.below(2));
      switch (chance.below(200)) {
        case 0:
          board.cut();
          break;
        case 1:
          board.isReachable = chance.below(4) != 0;
          break;
        case 2:
          board.writeAtOnce = chance.below(3) == 0 ? 0 : 1 + chance.below(5000);
          break;
        case 3:
          board.readAtOnce = 1 + chance.below(500);
          break;
        case 4:
          board.broker.confirms = chance.below(4) != 0;
          break;
        case 5:
          board.broker.sendRaw(damage(std::string("\x32\x07\x00\x01t\x00\x05xx", 9), chance));
          break;
        case 6:
        case 7:
        case 8: {
          const uint32_t which = chance.below(4);
          const std::string text = chance.below(2) ? commands[which] : damage(commands[which], chance);
          board.broker.send(std::string("otc/v1/dolum-1/cmd/") + names[which], text);
          break;
        }
        default:
          break;
      }
      node.loop();
      board.tick += chance.below(100) == 0 ? 5000 : 20;
    }
    CHECK(!board.broker.isBroken && !board.isRuleBroken);
    // Every report has the next number, or a new full report starts.
    board.isReachable = true;
    board.writeAtOnce = board.readAtOnce = 100000;
    board.broker.confirms = true;
    for (int i = 0; i < 8000; ++i) {
      node.loop();
      board.tick += 20;
    }
    CHECK(node.isOnline());
    uint64_t last = 0;
    for (const Published& p : board.broker.published) {
      if (p.topic != "otc/v1/dolum-1/pins") continue;
      std::string text = p.text;
      JsonReader json(text.data(), text.size());
      std::string_view name;
      uint64_t seq = 0;
      while (json.nextField(name)) {
        if (name == "seq") json.readNumber(seq);
        else json.skipValue();
      }
      CHECK(json.isComplete() && seq > last);
      last = seq;
    }
    CHECK(last > 5);
  }
}
