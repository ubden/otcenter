// What only the ESP32 family does.
#include <cstring>

#include "OtcNode.h"
#include "check.h"
#include "chip.h"

extern "C" bool verifyRollbackLater();

namespace {

otc::Board& board() { return otc::chip::board(); }
const uint8_t* bytes(const char* text) { return reinterpret_cast<const uint8_t*>(text); }

}  // namespace

TEST(esp32_writes_a_program_step_by_step) {
  chip = {};
  CHECK(board().programRoom() == 0x140000);
  CHECK(!board().beginProgram(0x140001));
  CHECK(board().beginProgram(6));
  CHECK(!chip.isErasedAtOnce);
  CHECK(board().writeProgram(bytes("abc"), 3) && board().writeProgram(bytes("def"), 3));
  CHECK(!board().selectProgram());
  CHECK(board().endProgram() && chip.openUpdates == 0);
  CHECK(chip.slot == "abcdef" && chip.bootSelections == 0);
  CHECK(board().selectProgram() && chip.bootSelections == 1);
  // Given up after it was whole: it can no longer be chosen.
  board().dropProgram();
  CHECK(!board().selectProgram() && chip.bootSelections == 1);
}

// A stranger in place of the server sends packets that TLS ignores, faster than they are read.
TEST(esp32_comes_back_from_a_server_that_never_stops) {
  chip = {};
  const uint8_t certificate[32] = {};
  otc::LinkTarget target;
  target.host = "10.0.1.5";
  target.port = 8883;
  target.certificate = certificate;
  chip.isNoisy = true;
  chip.server.answer.assign(100000, 'w');
  board().openLink(target);
  size_t before = chip.server.answer.size();
  for (int i = 0; i < 10; ++i) {
    CHECK(board().linkState() == otc::LinkState::Opening);
    CHECK(before - chip.server.answer.size() <= 8192);
    before = chip.server.answer.size();
  }
  CHECK(before < 100000);
  board().closeLink();

  chip = {};
  Sha256 sha;
  uint8_t right[32];
  sha.begin();
  sha.add(bytes(chip.server.certificate.c_str()), chip.server.certificate.size());
  sha.end(right);
  target.certificate = right;
  board().openLink(target);
  for (int i = 0; i < 5; ++i) board().linkState();
  CHECK(board().linkState() == otc::LinkState::Open);
  chip.isNoisy = true;
  chip.server.answer.assign(100000, 'w');
  uint8_t piece[100];
  CHECK(board().readLink(piece, sizeof piece) == 0 && chip.server.answer.size() >= 100000 - 8192);
  board().closeLink();
}

TEST(esp32_gives_up_a_program) {
  chip = {};
  board().dropProgram();
  CHECK(board().beginProgram(6) && board().writeProgram(bytes("abc"), 3));
  CHECK(board().beginProgram(6) && chip.openUpdates == 1);
  board().dropProgram();
  CHECK(chip.openUpdates == 0);
  CHECK(!board().writeProgram(bytes("abc"), 3) && !board().endProgram() && !board().selectProgram());
  CHECK(board().beginProgram(6) && board().writeProgram(bytes("abcdef"), 6));
  chip.isImageRight = false;
  CHECK(!board().endProgram() && chip.openUpdates == 0 && !board().selectProgram());
}

TEST(esp32_with_one_slot_takes_no_program) {
  chip = {};
  chip.hasSecondSlot = false;
  CHECK(board().programRoom() == 0 && !board().beginProgram(6));
  otc::Facts facts;
  board().describe(facts);
  CHECK(!facts.canReturn);
  CHECK(otc::chip::hint()[0] != 0);
}

TEST(esp32_keeps_a_new_program_on_trial) {
  chip = {};
  CHECK(verifyRollbackLater() && chip.timerTime == 0);
  chip.state = ESP_OTA_IMG_PENDING_VERIFY;
  // Before setup(): the core must not mark the program as valid, and a clock must run.
  CHECK(verifyRollbackLater() && chip.timerTime == 190u * 1000 * 1000);
  CHECK(chip.confirmations == 0);
  otc::Facts facts;
  board().describe(facts);
  CHECK(facts.onTrial && facts.canReturn);
  CHECK(board().confirmProgram() && chip.confirmations == 1 && chip.timerTime == 0);
  board().returnToOldProgram();
  CHECK(chip.returns == 1 && chip.restarts == 1);
}

TEST(esp32_tells_what_it_is) {
  chip = {};
  otc::Facts facts;
  board().describe(facts);
  CHECK(!strcmp(facts.chip, "esp32") && !strcmp(facts.mac, "34:85:18:00:11:22"));
  CHECK(!strcmp(facts.project, "dolum") && !strcmp(facts.version, "1.4.0") && !strcmp(facts.slot, "app0"));
  CHECK(facts.revision == 301 && facts.hasElf && facts.elf[31] == 0xAB && !facts.onTrial);
  otc::Health health;
  board().measure(health);
  CHECK(health.heap == 200000 && health.heapMinimum == 150000 && health.largestBlock == 110000);
  CHECK(health.signal == -61 && health.reset == otc::Reset::Brownout && health.hasCrashRecord);
}

TEST(esp32_knows_an_empty_memory_from_a_broken_one) {
  chip = {};
  uint8_t record[4] = {};
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Nothing);
  CHECK(board().writeRecord(0, bytes("abcd"), 4));
  CHECK(board().readRecord(1, record, 4) == otc::Stored::Nothing);
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Found && !memcmp(record, "abcd", 4));
  chip.store["job0"] = "abc";
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Failed);
  chip.store["job0"] = "abcde";
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Failed);
  chip.storeError = 0x1101;
  CHECK(board().readRecord(1, record, 4) == otc::Stored::Failed && !board().writeRecord(1, record, 4));
}

TEST(esp32_reads_pins_as_they_are) {
  chip = {};
  chip.levels[4] = 1;
  CHECK(board().readLevel(4) == -1);  // Its input stage is off; the board does not switch it on.
  CHECK(!chip.isInput[4]);
  chip.isInput[4] = true;
  CHECK(board().readLevel(4) == 1);
  CHECK(board().readLevel(200) == -1);
  char name[25];
  board().pinName(4, name, sizeof name);
  CHECK(!strcmp(name, "GPIO4"));
  chip.millivolts[34] = 1234;
  double value = 0;
  CHECK(board().readAnalog(34, value) && value == 1234);
  CHECK(!board().readAnalog(25, value));  // The second converter belongs to the radio.
  CHECK(!board().readAnalog(5, value));   // No converter at all.
}

TEST(esp32_watchdog_watches_the_loop_of_the_node) {
  chip = {};
  board().startWatchdog();
  board().feedWatchdog();
  CHECK(chip.watchdogTime == 30000 && chip.watchdogMeals == 1);
}
