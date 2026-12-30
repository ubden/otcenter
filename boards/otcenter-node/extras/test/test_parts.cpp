// Pins, the memory of the board and the head of a program file.
#include <cstring>
#include <string>

#include "check.h"
#include "fake_board.h"
#include "otc/image.h"
#include "otc/job_memory.h"
#include "otc/pins.h"
#include "otc/text.h"

using namespace otc;

namespace {

PinList::Pin pin(std::string_view address, PinList::Source source = PinList::Source::Told) {
  PinList::Pin p;
  p.address = address;
  p.direction = Direction::In;
  p.source = source;
  return p;
}

std::string report(const PinList& pins, bool isFull) {
  static char out[kMessageLimit];
  JsonWriter json(out, sizeof out);
  json.beginObject();
  pins.write(json, isFull);
  json.endObject();
  return json.fits() ? std::string(out, json.size()) : "does not fit";
}

}  // namespace

TEST(only_real_addresses_are_pins) {
  PinList pins;
  CHECK(pins.add(pin("GPIO4")) && pins.add(pin("mcp1.3")) && !pins.add(pin("GPIO4")));
  for (const char* wrong : {"", "a b", "\"", "GPIO/4", "ş", "1234567890123456789012345"}) CHECK(!pins.add(pin(wrong)));
  CHECK(pins.count() == 2);
}

TEST(texts_are_copied_and_cut) {
  PinList pins;
  {
    std::string name;
    for (int i = 0; i < 70; ++i) name += "ı";
    PinList::Pin p = pin("GPIO4");
    p.name = name;
    CHECK(pins.add(p));
    name.assign(name.size(), '!');
  }
  std::string expected;
  for (int i = 0; i < 60; ++i) expected += "ı";
  CHECK(report(pins, true).find("\"n\":\"" + expected + "\"}") != std::string::npos);
}

TEST(a_full_report_always_fits) {
  PinList pins;
  size_t added = 0;
  for (int i = 0; i < 100; ++i) {
    const std::string address = "GPIO" + std::to_string(i);
    PinList::Pin p = pin(address);
    p.isAnalog = true;
    p.unit = "\"\"\"\"\"\"";
    p.name = i % 2 ? "\x01\x02\x03\x04\x05\x06\x07\x08\x09" : "Kapı";
    added += pins.add(p);
  }
  CHECK(added == pins.count() && added == kMaxPins);
  for (int i = 0; i < 100; ++i) pins.setTold("GPIO" + std::to_string(i), true, -8999999999999.875);
  CHECK(report(pins, true) != "does not fit");
  PinList wide;
  const std::string name(60, '\x01');
  for (int i = 0; i < 64; ++i) {
    const std::string address = "GPIO" + std::to_string(i);
    PinList::Pin p = pin(address);
    p.name = name;
    if (!wide.add(p)) break;
  }
  CHECK(wide.count() > 10 && wide.count() < 64);
  // A pin that did not fit takes no room away from a smaller one.
  CHECK(report(wide, true).size() <= kMessageLimit);
}

TEST(only_changes_are_news) {
  FakeBoard board;
  PinList pins;
  PinList::Pin p = pin("GPIO4", PinList::Source::Level);
  p.number = 4;
  pins.add(p);
  p = pin("GPIO27", PinList::Source::Level);
  p.number = 27;
  pins.add(p);
  pins.add(pin("mcp1.3"));
  board.levels[4] = 1;
  pins.look(board);
  CHECK(report(pins, true) ==
        R"({"full":true,"pins":[{"a":"GPIO4","d":"in","v":1},{"a":"GPIO27","d":"in"},{"a":"mcp1.3","d":"in"}]})");
  CHECK(pins.hasNews());
  pins.markTold();
  pins.look(board);
  CHECK(!pins.hasNews());
  board.levels[27] = 0;
  board.levels[4] = -1;
  pins.look(board);
  CHECK(report(pins, false) == R"({"full":false,"pins":[{"a":"GPIO4","d":"in"},{"a":"GPIO27","d":"in","v":0}]})");
  pins.markTold();
  // 7 is no level.
  CHECK(pins.setTold("mcp1.3", true, 7) && !pins.hasNews());
  CHECK(pins.setTold("mcp1.3", true, 1) && pins.hasNews());
  CHECK(!pins.setTold("GPIO4", true, 1) && !pins.setWritten(4, true));
}

// --- Memory ---

TEST(the_memory_survives_a_cut_in_every_place) {
  FakeBoard board;
  Memory memory(board);
  CHECK(memory.load() && memory.content.lastJob == 0);
  for (uint64_t n : {5ull, 6ull, (1ull << 53) - 1}) {
    memory.content.lastJob = n;
    memory.content.loaded[3] = static_cast<uint8_t>(n);
    memory.content.hasBeforeMode = n == 6;
    memory.content.beforeMode = static_cast<uint8_t>(n + 1);
    CHECK(memory.save());
    Memory again(board);
    CHECK(again.load() && again.content.hasBeforeMode == (n == 6) && !again.content.hasFileMode);
    CHECK(again.content.beforeMode == static_cast<uint8_t>(n + 1) && again.content.fileMode == 0);
    CHECK(again.load() && again.content.lastJob == n && again.content.loaded[3] == static_cast<uint8_t>(n));
  }
  const std::string older[2] = {board.records[0], board.records[1]};
  memory.content.lastJob = 1ull << 53;
  CHECK(memory.save());
  const int newer = board.records[0] == older[0] ? 1 : 0;
  const std::string whole = board.records[newer];
  for (size_t cut = 0; cut < whole.size(); ++cut) {
    board.records[newer] = whole.substr(0, cut) + std::string(whole.size() - cut, '\xFF');
    Memory after(board);
    CHECK(after.load() && after.content.lastJob == (1ull << 53) - 1);
    // And the next writing goes to the damaged place.
    after.content.lastJob = 77;
    CHECK(after.save());
    CHECK(board.records[newer ^ 1] == older[newer ^ 1]);
  }
}

TEST(a_memory_that_cannot_be_trusted_is_not_used) {
  FakeBoard board;
  Memory memory(board);
  memory.load();
  memory.content.lastJob = 9;
  // The very first writing was cut off: nothing was accepted yet.
  memory.save();
  const std::string first = board.records[0];
  board.records[0][20] ^= 1;
  CHECK(memory.load());
  board.records[0] = first;
  memory.load();
  memory.save();
  board.records[0][20] ^= 1;
  board.records[1][20] ^= 1;
  CHECK(!memory.load() && !memory.save());
  // What another program has left there means nothing.
  board.records[0].assign(Memory::kSize, '\x55');
  board.records[1].assign(Memory::kSize, '\xFF');
  Memory fresh(board);
  CHECK(fresh.load() && fresh.content.lastJob == 0);
  board.canReadRecord = false;
  CHECK(!fresh.load());
  board.canReadRecord = true;
  CHECK(fresh.load());
  board.canWriteRecord = false;
  CHECK(!fresh.save());
}

TEST(the_count_of_the_memory_may_overflow) {
  FakeBoard board;
  Memory memory(board);
  memory.load();
  memory.save();
  // Both copies get the largest counts.
  for (int i = 0; i < 2; ++i) memory.save();
  const auto setCount = [&](int which, uint32_t count) {
    std::string& r = board.records[which];
    memcpy(&r[4], &count, 4);
    const uint32_t sum = crc32(reinterpret_cast<const uint8_t*>(r.data()), r.size() - 4);
    memcpy(&r[r.size() - 4], &sum, 4);
  };
  setCount(0, 0xFFFFFFFE);
  setCount(1, 0xFFFFFFFF);
  for (uint64_t n = 1; n < 5; ++n) {
    Memory next(board);
    CHECK(next.load() && next.content.lastJob == n - 1);
    next.content.lastJob = n;
    CHECK(next.save());
  }
}

// --- Head of a program file ---

TEST(a_file_tells_its_chip) {
  const std::string elf(32, '\x4E');
  const auto verdict = [&](const std::string& file, const char* chip, int revision) {
    ImageHead head;
    head.begin(chip, revision);
    for (char c : file) head.add(reinterpret_cast<const uint8_t*>(&c), 1);
    return head.verdict();
  };
  using V = ImageHead::Verdict;
  const std::string file = programFile(9, 0, 199, elf, 1000);
  CHECK(verdict(file, "esp32s3", 2) == V::Fits && verdict(file, "esp32s3", -1) == V::Fits);
  CHECK(verdict(file, "esp32s3", 199) == V::Fits && verdict(file, "esp32s3", 200) == V::OtherRevision);
  CHECK(verdict(file, "esp32", 2) == V::OtherChip && verdict(file, "esp32x9", 2) == V::OtherChip);
  CHECK(verdict(programFile(9, 100, 0, elf, 1000), "esp32s3", 999) == V::Fits);
  CHECK(verdict(programFile(9, 100, 0, elf, 1000), "esp32s3", 99) == V::OtherRevision);
  CHECK(verdict(file.substr(0, 207), "esp32s3", 2) == V::Unknown);
  CHECK(verdict("no program", "esp32s3", 2) == V::OtherChip && verdict("", "esp32s3", 2) == V::Unknown);
  std::string plain = file;
  plain[0x20] = 0;
  CHECK(verdict(plain, "esp32s3", 2) == V::OtherChip && verdict(plain, "esp8266", -1) == V::Fits);
}
