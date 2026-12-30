// What only the ESP8266 does.
#include <cstring>

#include "OtcNode.h"
#include "check.h"
#include "chip.h"

extern uint32_t fakeFilesSize;

namespace {

otc::Board& board() { return otc::chip::board(); }
const uint8_t* bytes(const char* text) { return reinterpret_cast<const uint8_t*>(text); }

const uint8_t kAnyCertificate[32] = {};

otc::LinkState openLink() {
  otc::LinkTarget target;
  target.host = "10.0.1.5";
  target.port = 8883;
  target.certificate = kAnyCertificate;
  board().openLink(target);
  otc::LinkState state = otc::LinkState::Opening;
  for (int i = 0; i < 5; ++i) {
    state = board().linkState();
    network();
  }
  return state;
}

}  // namespace

TEST(esp8266_tells_the_bootloader_at_the_very_end) {
  chip = {};
  CHECK(board().programRoom() == 0x80000);
  CHECK(board().beginProgram(6));
  CHECK(board().writeProgram(bytes("abc"), 3));
  CHECK(!board().endProgram());
  CHECK(board().writeProgram(bytes("def"), 3));
  CHECK(!board().writeProgram(bytes("g"), 1));
  CHECK(board().endProgram() && chip.copies == 0);
  // A restart now would still start the old program: the Updater waits for the last byte.
  CHECK(chip.update == "abcde");
  CHECK(board().selectProgram() && chip.copies == 1 && chip.update == "abcdef");
  CHECK(!board().selectProgram() && chip.copies == 1);
}

TEST(esp8266_gives_up_a_program) {
  chip = {};
  board().dropProgram();
  CHECK(board().beginProgram(6) && board().writeProgram(bytes("abcdef"), 6) && board().endProgram());
  board().dropProgram();
  CHECK(chip.copies == 0 && chip.updateSize == 0 && !board().selectProgram());
  CHECK(board().beginProgram(3) && board().writeProgram(bytes("a"), 1));
  CHECK(board().beginProgram(3) && board().writeProgram(bytes("ab"), 2) && board().writeProgram(bytes("c"), 1));
  chip.isUpdateRight = false;
  CHECK(!board().selectProgram() && chip.copies == 0);
}

// Must run before the sketches: once the area for files is open it stays open. The linker takes
// the files by name and the last one runs first.
TEST(esp8266_keeps_its_records_in_files) {
  chip = {};
  uint8_t record[4] = {};
  fakeFilesSize = 0;
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Failed);
  CHECK(strstr(otc::chip::hint(), "FS") != nullptr);
  fakeFilesSize = 0x100000;
  // Something that is no file system and not empty is never formatted.
  chip.isFormatted = false;
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Failed && !board().writeRecord(0, record, 4));
  CHECK(chip.formats == 0);
  chip.isAreaEmpty = true;
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Nothing && chip.formats == 1);
  CHECK(board().writeRecord(0, bytes("abcd"), 4) && board().writeRecord(1, bytes("efgh"), 4));
  CHECK(board().readRecord(1, record, 4) == otc::Stored::Found && !memcmp(record, "efgh", 4));
  chip.losesWrites = true;
  CHECK(!board().writeRecord(0, bytes("ijkl"), 4));
  chip.losesWrites = false;
  chip.files["/otcenter0"] = "abc";
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Failed);
  chip.files["/otcenter0"] = "";
  CHECK(board().readRecord(0, record, 4) == otc::Stored::Nothing);
}

TEST(esp8266_fails_cleanly_without_memory) {
  // In this order there is no room for the second stack, the session, the receive buffer.
  for (const uint32_t heap : {5000u, 12000u, 14000u, 16000u}) {
    chip = {};
    chip.heap = heap;
    CHECK(openLink() == otc::LinkState::Closed);
    CHECK(!chip.hasAborted && chip.stackUsers == 0 && chip.heap == heap);
    CHECK(strstr(otc::chip::problem(), "memory") != nullptr);
  }
  chip = {};
  CHECK(openLink() == otc::LinkState::Opening);
  CHECK(!otc::chip::problem()[0]);
  board().closeLink();
  CHECK(chip.stackUsers == 0);
  uint8_t key[65] = {4};
  uint8_t signature[64] = {};
  chip.heap = 5000;
  CHECK(!board().isSigned(key, kAnyCertificate, signature) && !chip.hasAborted);
}

// OTCenter keeps its records below 4 KB. A server that does not has to be found by its name.
TEST(esp8266_names_a_record_that_is_too_large) {
  const auto fetch = [](size_t size) {
    // In the toy language of the fake: the certificate, the end of the chain, one record.
    const std::string certificate = chip.server.certificate;
    std::string answer = std::string("C\0", 2) + static_cast<char>(certificate.size()) + certificate;
    answer += std::string("E\0\0D", 4) + static_cast<char>(size >> 8) + static_cast<char>(size);
    const std::string head = "HTTP/1.1 200 OK\r\nContent-Length: 100000\r\n\r\n";
    chip.server.answer = answer + head + std::string(size - head.size(), 'x');
    chip.server.endsThen = false;
    uint8_t hash[32];
    board().beginHash();
    board().addToHash(bytes(certificate.c_str()), certificate.size());
    board().endHash(hash);
    CHECK(board().openDownload("https://10.0.1.5:8443/x", hash));
    size_t received = 0;
    otc::Fetch last = otc::Fetch::Waiting;
    for (int i = 0; i < 500 && last != otc::Fetch::Failed; ++i) {
      uint8_t piece[1024];
      size_t now = 0;
      last = board().readDownload(piece, sizeof piece, now);
      if (last == otc::Fetch::Data) received += now;
      network();
    }
    board().closeDownload();
    CHECK((last == otc::Fetch::Failed) == (received == 0));
    return received;
  };
  chip = {};
  // With what encryption adds. The two kinds of overhead of the fake are smaller than the real.
  CHECK(fetch(4096 + 24) > 4000 && !otc::chip::problem()[0]);
  CHECK(fetch(16384) == 0 && strstr(otc::chip::problem(), "OTC_DOWNLOAD_RECORD") != nullptr);
  // The next attempt starts anew, and this chip has given back everything.
  CHECK(fetch(1000) > 900 && !otc::chip::problem()[0]);
  CHECK(chip.stackUsers == 0 && !chip.hasAborted);
}

TEST(esp8266_gives_back_what_it_took_when_the_connection_breaks) {
  chip = {};
  chip.server.answer = "hello";
  otc::LinkTarget target;
  target.host = "10.0.1.5";
  target.port = 1883;
  board().openLink(target);
  for (int i = 0; i < 5; ++i) {
    board().linkState();
    network();
  }
  CHECK(openPbufs() == 1);
  breakConnection();
  uint8_t piece[10];
  CHECK(board().readLink(piece, 3) == 3 && board().readLink(piece, 10) == 2 && openPbufs() == 0);
  CHECK(board().readLink(piece, 10) == -1);
  chip.server.answer = "again";
  board().openLink(target);
  for (int i = 0; i < 5; ++i) {
    board().linkState();
    network();
  }
  CHECK(openPbufs() == 1);
  board().closeLink();
  CHECK(openPbufs() == 0);
}

// Without Wi-Fi nobody confirms the bytes that wait in lwIP: they must not stay in the memory.
TEST(esp8266_keeps_no_connection_without_wifi) {
  for (const bool hasWifi : {true, false}) {
    chip = {};
    otc::LinkTarget target;
    target.host = "10.0.1.5";
    target.port = 1883;
    board().openLink(target);
    for (int i = 0; i < 5; ++i) {
      board().linkState();
      network();
    }
    CHECK(board().writeLink(bytes("hello"), 5) == 5);
    chip.hasAddress = hasWifi;
    board().closeLink();
    CHECK(chip.aborts == (hasWifi ? 0 : 1));
  }
}

TEST(esp8266_tells_what_it_is) {
  chip = {};
  otc::Facts facts;
  board().describe(facts);
  CHECK(!strcmp(facts.chip, "esp8266") && !strcmp(facts.mac, "34:85:18:00:11:22"));
  CHECK(facts.revision == -1 && !facts.hasElf && !facts.canReturn && !facts.onTrial && !facts.slot[0]);
  otc::Health health;
  board().measure(health);
  CHECK(health.heap == 40000 && health.heapMinimum == -1 && health.largestBlock == 36000);
  CHECK(health.signal == -61 && health.reset == otc::Reset::Software);
  const std::pair<int, otc::Reset> known[] = {
      {0, otc::Reset::PowerOn},  {1, otc::Reset::Watchdog}, {2, otc::Reset::Panic},
      {3, otc::Reset::Watchdog}, {5, otc::Reset::DeepSleep}, {6, otc::Reset::External},
      {9, otc::Reset::Unknown}};
  for (const auto& [reason, reset] : known) {
    chip.reason = reason;
    board().describe(facts);
    board().measure(health);
    CHECK(health.reset == reset);
  }
  char name[25];
  board().pinName(17, name, sizeof name);
  CHECK(!strcmp(name, "A0"));
  double value = 0;
  CHECK(board().readAnalog(17, value) && value == 512 && !board().readAnalog(4, value));
}

// The end of its patience is an endless loop that only the chip can leave; it is not tried here.
TEST(esp8266_watchdog_is_patient_while_it_is_fed) {
  chip = {};
  board().startWatchdog();
  for (int i = 0; i < 100; ++i) {
    if (i % 29 == 0) board().feedWatchdog();
    chip.everySecond();
  }
}
