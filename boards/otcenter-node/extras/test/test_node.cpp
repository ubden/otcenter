// The whole node against a broker in memory.
#include <cstring>
#include <memory>
#include <string>

#include "check.h"
#include "fake_board.h"
#include "otc/json_reader.h"

using namespace otc;

namespace {

constexpr const char* kUrl = "https://10.0.1.5:8443/iot/v1/files/abc";
const std::string kNewElf(32, '\x4E');

const SigningKey& key() {
  static const SigningKey k;
  return k;
}

std::string quoted(const std::string& text) {
  std::string out = "\"";
  for (char c : text) {
    if (c == '"' || c == '\\') out += '\\';
    out += c;
  }
  return out + "\"";
}

struct JobText {
  std::string device = "dolum-1";
  std::string mac = "34:85:18:00:11:22";
  std::string chip = "esp32s3";
  std::string size;
  std::string sha256;
  std::string elf = std::string(64, 'e');
  std::string url = kUrl;
  std::string until = "1798000600";
  std::string n = "42";
  std::string more;

  explicit JobText(const std::string& file)
      : size(std::to_string(file.size())),
        sha256(sha256Hex(reinterpret_cast<const uint8_t*>(file.data()), file.size())) {}
  std::string text() const {
    return "{\"device\":\"" + device + "\",\"mac\":\"" + mac + "\",\"chip\":\"" + chip +
           "\",\"project\":\"dolum-olcum\",\"version\":\"1.5.0\",\"elf\":\"" + elf +
           "\",\"size\":" + size + ",\"sha256\":\"" + sha256 + "\",\"url\":\"" + url + "\",\"until\":" + until +
           ",\"n\":" + n + more + "}";
  }
};

int safeCalls = 0;
Node* safeNode = nullptr;

struct Plant {
  FakeBoard board;
  std::unique_ptr<Node> node;
  Config config;
  std::string keyText = hexOf(key().publicKey(), 65);
  std::string certificate = std::string(64, 'c');
  std::string file = programFile(9, 0, 199, kNewElf, 5000);

  Plant() {
    config.name = "dolum-1";
    config.password = "geheim";
    config.broker = "10.0.1.5";
    config.port = 1883;
    config.loadKey = keyText.c_str();
    config.loadCertificate = certificate.c_str();
    board.levels[4] = 1;
    board.measured[34] = 1650;
    boot();
  }
  // The board starts again: only its flash has survived.
  void boot() {
    board.cut();
    board.broker.published.clear();
    board.log.clear();
    board.tick = 0;
    node = std::make_unique<Node>(board);
    node->input(4, "Kapı");
    node->used(21, "I2C SDA");
    node->input(27);
    node->analog(34, "Basınç");
    node->output(25, "Vana");
    node->external("mcp1.3", Direction::Out, "Lamba");
    safeCalls = 0;
    safeNode = node.get();
    node->safeState([] {
      ++safeCalls;
      safeNode->write(25, false);
    });
  }
  void begin() { CHECK(node->begin(config)); }
  void run(uint32_t milliseconds, uint32_t step = 10) {
    for (uint32_t done = 0; done < milliseconds; done += step) {
      node->loop();
      board.tick += step;
      const int64_t second = 1000 / step;
      if (done / step % second == 0) ++board.time;
    }
  }
  void command(const std::string& what, const std::string& text, bool isKept = false) {
    board.broker.send("otc/v1/dolum-1/cmd/" + what, text, 1, isKept);
  }
  std::string load(const std::string& job, const std::string& id = "b21c", const SigningKey& by = key()) {
    const std::string text = "{\"v\":1,\"id\":\"" + id + "\",\"job\":" + quoted(job) + ",\"sig\":\"" + base64(by.sign(job)) + "\"}";
    command("load", text);
    return text;
  }
  // What is signed for the two words, with the number of the last job.
  std::string word(const std::string& what, const std::string& n) const {
    return "otc1 " + what + " dolum-1 34:85:18:00:11:22 " + n;
  }
  void restart(const std::string& id, const std::string& load, const std::string& n = "42") {
    send("restart", id, "load", load, word("restart", n));
  }
  void confirm(const std::string& id, const std::string& elf, const std::string& n = "42") {
    send("confirm", id, "elf", elf, word("confirm", n) + " " + elf);
  }
  void send(const std::string& what, const std::string& id, const std::string& field, const std::string& value,
            const std::string& toSign, const SigningKey& by = key()) {
    command(what, "{\"v\":1,\"id\":\"" + id + "\",\"" + field + "\":\"" + value + "\",\"sig\":\"" +
                      base64(by.sign(toSign)) + "\"}");
  }
  void offer() {
    Download d;
    d.file = file;
    board.downloads[kUrl] = d;
  }
  // All texts below one topic, joined with a space.
  std::vector<std::string> said(const std::string& topic) const {
    std::vector<std::string> out;
    for (const Published& p : board.broker.published) {
      if (p.topic == "otc/v1/dolum-1/" + topic) out.push_back(p.text);
    }
    return out;
  }
  // The states and reasons in the replies to one id.
  std::string replies(const std::string& id = "b21c") const {
    std::string out;
    for (std::string text : said("reply/" + id)) {
      JsonReader json(text.data(), text.size());
      std::string_view name;
      std::string_view value;
      while (json.nextField(name)) {
        if (name == "state" || name == "why") {
          json.readText(value);
          out += (out.empty() ? "" : " ") + std::string(value);
        } else {
          json.skipValue();
        }
      }
      CHECK(json.isComplete());
    }
    return out;
  }
  // The one answer to a job.
  std::string verdict(const JobText& job, const std::string& id) {
    offer();
    load(job.text(), id);
    run(200);
    return replies(id);
  }
};

constexpr char kStatusHead[] =
    R"({"v":1,"online":true,"chip":"esp32s3","mac":"34:85:18:00:11:22","ip":"10.0.4.17","lib":"0.1.0","project":"dolum-olcum","version":"1.4.0","elf":")";

bool has(const std::string& text, const std::string& part) { return text.find(part) != std::string::npos; }

}  // namespace

TEST(a_board_introduces_itself) {
  Plant p;
  p.begin();
  p.node->write(25, true);
  p.node->tell("mcp1.3", 1);
  p.run(500);
  const auto& all = p.board.broker.published;
  CHECK(all.size() == 3);
  if (all.size() != 3) return;
  CHECK(all[0].topic == "otc/v1/dolum-1/status" && all[0].qos == 1 && all[0].isKept);
  CHECK(all[0].text == kStatusHead + std::string(64, '3').replace(1, 63, "f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f") +
                           R"(","slot":"ota_0","rev":2,"confirmed":true,"returned":false})");
  CHECK(all[1].topic == "otc/v1/dolum-1/health" && all[1].qos == 1 && all[1].isKept);
  CHECK(all[1].text ==
        R"({"v":1,"up":0,"heap":182000,"heap_min":141000,"block":110000,"rssi":-61,"reset":"power_on","crash":false})");
  CHECK(all[2].topic == "otc/v1/dolum-1/pins" && all[2].qos == 0 && !all[2].isKept);
  CHECK(all[2].text ==
        R"({"v":1,"seq":1,"full":true,"pins":[{"a":"GPIO4","d":"in","v":1,"n":"Kapı"},{"a":"GPIO21","d":"other","f":"I2C SDA"},{"a":"GPIO27","d":"in"},{"a":"GPIO34","d":"in","an":true,"v":1650,"u":"mV","n":"Basınç"},{"a":"GPIO25","d":"out","v":1,"n":"Vana"},{"a":"mcp1.3","d":"out","v":1,"n":"Lamba"}]})");
  CHECK(p.board.broker.subscriptions == 1 && has(p.board.broker.lastHello, "otc/v1/dolum-1/status"));
  CHECK((p.board.written == std::vector<std::pair<int, bool>>{{25, true}}));
}

TEST(what_the_chip_cannot_tell_is_left_out) {
  Plant p;
  p.board.health = Health();
  p.board.facts.revision = -1;
  p.board.facts.slot[0] = 0;
  p.board.facts.hasElf = false;
  p.begin();
  p.run(200);
  CHECK(p.said("health")[0] == R"({"v":1,"up":0,"reset":"unknown","crash":false})");
  const std::string status = p.said("status")[0];
  CHECK(!has(status, "elf") && !has(status, "rev") && !has(status, "slot"));
}

TEST(a_minute_brings_health_and_a_full_report) {
  Plant p;
  p.begin();
  p.run(181000);
  CHECK(p.said("health").size() == 4 && p.said("pins").size() == 4 && p.said("status").size() == 1);
  CHECK(has(p.said("health")[3], "\"up\":180,") && has(p.said("pins")[3], "\"seq\":4,\"full\":true"));
  CHECK(p.board.watchdogMeals >= 18000);
}

TEST(live_pins_follow_a_request_and_end_with_it) {
  Plant p;
  p.begin();
  p.run(500);
  p.board.levels[4] = 0;
  p.run(2000);
  CHECK(p.said("pins").size() == 1);
  p.command("pins", R"({"v":1,"id":"7f3a","every_ms":1000,"for_s":20})");
  p.run(100);
  CHECK(p.replies("7f3a") == "accepted");
  CHECK(p.said("pins").size() == 2 && has(p.said("pins")[1], "\"seq\":2,\"full\":true"));
  p.run(2000);
  CHECK(p.said("pins").size() == 2);
  p.board.levels[4] = 1;
  p.node->write(25, true);
  p.run(200);
  CHECK(p.said("pins").size() == 3);
  CHECK(p.said("pins")[2] ==
        R"({"v":1,"seq":3,"full":false,"pins":[{"a":"GPIO4","d":"in","v":1,"n":"Kapı"},{"a":"GPIO25","d":"out","v":1,"n":"Vana"}]})");
  // It changes all the time, but goes out once a second.
  for (int i = 0; i < 100; ++i) {
    p.board.levels[4] = i % 2;
    p.run(50);
  }
  CHECK(p.said("pins").size() >= 7 && p.said("pins").size() <= 9);
  p.run(14000);
  const size_t before = p.said("pins").size();
  p.board.levels[4] = 7;
  p.run(3000);
  CHECK(p.said("pins").size() == before);
}

TEST(only_requests_within_the_limits_are_accepted) {
  Plant p;
  p.begin();
  p.run(200);
  int id = 0x10;
  for (const char* rest : {
           R"("every_ms":199,"for_s":20})", R"("every_ms":1000,"for_s":61})", R"("every_ms":1000,"for_s":0})",
           R"("every_ms":60001,"for_s":20})", R"("every_ms":9007199254740991,"for_s":20})",
           R"("every_ms":1000})", R"("for_s":20})", R"("every_ms":"1000","for_s":20})", R"("every_ms":1000,"for_s":-1})",
           R"("every_ms":1000,"for_s":20,"for_s":30})", R"("every_ms":1000,"for_s":20)",
       }) {
    p.command("pins", "{\"v\":1,\"id\":\"" + std::to_string(id++) + "\"," + rest);
  }
  p.command("pins", R"([1,"20",1000,20])");
  p.command("pins", R"({"v":2,"id":"20","every_ms":1000,"for_s":20})");
  p.command("pins", R"({"id":"21","every_ms":1000,"for_s":20})");
  p.command("pins", R"({"v":1,"id":"../x","every_ms":1000,"for_s":20})");
  p.command("pins", R"({"v":1,"id":"","every_ms":1000,"for_s":20})");
  p.command("pins", R"({"v":1,"id":"22","every_ms":1000,"for_s":20})", true);
  p.command("pins", "");
  p.command("pins", "[]");
  p.board.broker.send("otc/v1/dolum-2/cmd/pins", R"({"v":1,"id":"23","every_ms":1000,"for_s":20})");
  p.board.broker.send("otc/v1/dolum-1/cmd/pins/x", R"({"v":1,"id":"24","every_ms":1000,"for_s":20})");
  p.board.broker.send("otc/v1/dolum-1/cmd/", R"({"v":1,"id":"25","every_ms":1000,"for_s":20})");
  p.board.broker.send("x", R"({"v":1,"id":"26","every_ms":1000,"for_s":20})");
  p.run(500);
  CHECK(p.board.broker.published.size() == 3 && p.board.broker.confirmed.size() == 23);
  p.command("pins", R"({"new":[1],"v":1,"id":"27","every_ms":200,"for_s":60})");
  p.run(100);
  CHECK(p.replies("27") == "accepted");
}

TEST(a_wrong_configuration_is_named) {
  const auto problem = [](void (*change)(Config&)) {
    Plant p;
    change(p.config);
    CHECK(!p.node->begin(p.config));
    p.run(500);
    CHECK(p.board.openings == 0);
    return std::string(p.node->problem());
  };
  CHECK(has(problem([](Config& c) { c.name = "Dolum 1"; }), "name"));
  CHECK(has(problem([](Config& c) { c.name = nullptr; }), "name"));
  CHECK(has(problem([](Config& c) { c.broker = ""; }), "broker"));
  CHECK(has(problem([](Config& c) { c.brokerCertificate = "12"; }), "certificate"));
  CHECK(has(problem([](Config& c) { c.loadKey = "04"; }), "key"));
  CHECK(has(problem([](Config& c) { c.loadCertificate = nullptr; }), "key"));
  static const std::string longPassword(65, 'p');
  CHECK(has(problem([](Config& c) { c.password = longPassword.c_str(); }), "password"));
  Plant p;
  CHECK(!p.node->write(4, true) && p.board.written.empty() && has(p.node->problem(), "output()"));
}

TEST(the_longest_names_fit) {
  Plant p;
  const std::string name(32, 'n');
  const std::string password(64, 'p');
  const std::string id(32, 'a');
  p.config.name = name.c_str();
  p.config.password = password.c_str();
  p.begin();
  p.run(200);
  p.board.broker.send("otc/v1/" + name + "/cmd/pins", "{\"v\":1,\"id\":\"" + id + "\",\"every_ms\":200,\"for_s\":60}");
  p.run(200);
  CHECK(p.board.broker.published.size() == 5 && !p.board.broker.isBroken);
  CHECK(p.board.broker.published[3].topic == "otc/v1/" + name + "/reply/" + id);
}

// --- Loading ---

TEST(a_program_is_loaded_step_by_step) {
  Plant p;
  p.begin();
  p.run(500);
  p.node->write(25, true);
  p.offer();
  p.load(JobText(p.file).text());
  p.run(3000);
  CHECK(p.replies() == "accepted fetching ready");
  CHECK(p.said("reply/b21c")[1] == R"({"v":1,"id":"b21c","state":"fetching","done":0,"size":5000})");
  // The number was stored before the download, and nothing else has changed.
  CHECK((p.board.log == std::vector<std::string>{"watchdog", "record", "begin", "download", "end"}));
  CHECK(p.board.slot == p.file && safeCalls == 0);
  CHECK(p.said("status").size() == 1);

  p.restart("c03d", "b21c");
  p.run(1000);
  CHECK(p.replies("c03d") == "accepted" && safeCalls == 1);
  CHECK((p.board.log == std::vector<std::string>{"watchdog", "record", "begin", "download", "end", "record", "select", "restart"}));
  CHECK((p.board.written.back() == std::pair<int, bool>{25, false}));
  CHECK(p.said("status").size() == 2 && p.said("status")[1] == R"({"v":1,"online":false})");
  CHECK(p.board.broker.published.back().topic == "otc/v1/dolum-1/status" && p.board.broker.published.back().isKept);
  CHECK(p.board.broker.goodbyes == 1 && !p.board.isOpen);

  // The new program is on trial.
  memcpy(p.board.facts.elf, kNewElf.data(), 32);
  p.board.facts.onTrial = true;
  p.boot();
  p.begin();
  p.run(500);
  CHECK(has(p.said("status")[0], "\"confirmed\":false,\"returned\":false") && !p.node->isConfirmed());
  // It takes no job, and is not confirmed for another one.
  JobText next(p.file);
  next.n = "43";
  CHECK(p.verdict(next, "aa") == "refused busy");
  p.confirm("d0", std::string(64, '3'));
  p.run(100);
  CHECK(p.replies("d0") == "refused load" && !p.node->isConfirmed());
  p.confirm("d1", hexOf(p.board.facts.elf, 32));
  p.confirm("d1", hexOf(p.board.facts.elf, 32));
  p.run(100);
  CHECK(p.replies("d1") == "accepted accepted" && p.node->isConfirmed());
  const auto& all = p.board.broker.published;
  CHECK(all.back().topic == "otc/v1/dolum-1/status" && has(all.back().text, "\"confirmed\":true,\"returned\":false"));
  CHECK(p.said("status").size() == 2);
  // Its trial is over, and the old job stays used up.
  p.run(200000);
  CHECK(p.board.log.back() != "return" && p.board.log.back() != "restart");
  CHECK(p.verdict(JobText(p.file), "ab") == "refused replayed");
}

TEST(every_check_in_its_order) {
  Plant p;
  p.begin();
  p.run(200);
  const SigningKey foreign;
  int id = 0x100;
  const auto verdict = [&](void (*change)(JobText&)) {
    JobText job(p.file);
    // Everything behind the first wrong thing is wrong as well.
    change(job);
    return p.verdict(job, std::to_string(id++));
  };
  CHECK(verdict([](JobText& j) { j.device = "dolum-2"; j.chip = "esp32"; }) == "refused device");
  CHECK(verdict([](JobText& j) { j.mac = "34:85:18:00:11:23"; j.until = "1"; }) == "refused device");
  CHECK(verdict([](JobText& j) { j.chip = "esp32"; j.until = "1"; }) == "refused chip");
  CHECK(verdict([](JobText& j) { j.until = "1797999999"; j.n = "0"; }) == "refused expired");
  CHECK(verdict([](JobText& j) { j.n = "0"; j.size = "0"; }) == "refused replayed");
  CHECK(verdict([](JobText& j) { j.size = "0"; }) == "refused size");
  CHECK(verdict([](JobText& j) { j.size = "2000001"; }) == "refused space");
  CHECK(verdict([](JobText& j) { j.size = "9007199254740991"; }) == "refused space");
  // What cannot be read.
  CHECK(verdict([](JobText& j) { j.more = ",\"n\":43"; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.more = ",\"device\":\"dolum-1\""; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.more = ",\"\\u006e\":43"; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.more = ",\"x\":" + std::string(500, '['); }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.size = "\"5000\""; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.n = "42.0"; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.until = "-5"; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.sha256 = "12"; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.sha256 = std::string(64, 'A'); }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.elf = std::string(64, 'E'); }) == "refused signature");
  // Larger numbers do not survive every JSON reader.
  CHECK(verdict([](JobText& j) { j.size = "9007199254740992"; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.n = "9007199254740992"; }) == "refused signature");
  CHECK(verdict([](JobText& j) { j.device = "dolum-1\\u0000"; }) == "refused device");
  // Signed by somebody else, or not for this text.
  JobText job(p.file);
  p.load(job.text(), "200", foreign);
  p.command("load", "{\"v\":1,\"id\":\"201\",\"job\":" + quoted(job.text()) + ",\"sig\":\"" + base64(key().sign("x")) + "\"}");
  p.command("load", "{\"v\":1,\"id\":\"202\",\"job\":" + quoted(job.text()) + ",\"sig\":\"AAAA\"}");
  p.command("load", "{\"v\":1,\"id\":\"203\",\"job\":\"no job\",\"sig\":\"" + base64(key().sign("no job")) + "\"}");
  p.run(200);
  for (const char* i : {"200", "201", "202", "203"}) CHECK(p.replies(i) == "refused signature");
  // None of all this has cost a number or touched the slot.
  CHECK(p.board.log == std::vector<std::string>{"watchdog"});
  CHECK(verdict([](JobText& j) { j.more = ",\"new\":{\"x\":[1]}"; }) == "accepted fetching ready");
  // The number is used up, equal or smaller.
  CHECK(verdict([](JobText&) {}) == "refused replayed");
  CHECK(verdict([](JobText& j) { j.n = "41"; }) == "refused replayed");
}

TEST(without_a_key_a_clock_or_a_memory_nothing_is_loaded) {
  {
    Plant p;
    p.config.loadKey = p.config.loadCertificate = nullptr;
    p.begin();
    p.run(200);
    CHECK(p.verdict(JobText(p.file), "1") == "refused signature");
  }
  {
    Plant p;
    p.board.knowsTime = false;
    p.begin();
    p.run(200);
    CHECK(p.verdict(JobText(p.file), "1") == "refused expired");
    p.board.knowsTime = true;
    CHECK(p.verdict(JobText(p.file), "2") == "accepted fetching ready");
  }
  {
    Plant p;
    p.board.canReadRecord = false;
    p.begin();
    p.run(200);
    CHECK(p.verdict(JobText(p.file), "1") == "refused storage" && has(p.node->problem(), "memory"));
    p.confirm("2", std::string(64, '3').replace(1, 63, "f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f3f"), "0");
    p.run(100);
    CHECK(p.replies("2") == "refused storage");
  }
  {
    Plant p;
    p.begin();
    p.run(200);
    p.board.canWriteRecord = false;
    CHECK(p.verdict(JobText(p.file), "1") == "refused storage");
    p.board.canWriteRecord = true;
    CHECK(p.verdict(JobText(p.file), "2") == "accepted fetching ready");
  }
}

TEST(what_is_wrong_with_a_file) {
  int id = 0x300;
  Plant p;
  p.begin();
  p.run(200);
  uint64_t n = 50;
  const auto end = [&](const std::string& sent, const std::string& promised, void (*change)(Download&) = nullptr) {
    Download d;
    d.file = sent;
    if (change) change(d);
    p.board.downloads[kUrl] = d;
    JobText job(promised);
    job.n = std::to_string(n++);
    p.board.log.clear();
    p.load(job.text(), std::to_string(id));
    p.run(2500);
    CHECK(p.board.log.back() == "drop" || p.board.log.back() == "end");
    return p.replies(std::to_string(id++));
  };
  const std::string& good = p.file;
  std::string damaged = good;
  damaged[4000] ^= 1;
  CHECK(end(damaged, good) == "accepted fetching failed hash");
  // Damaged in its head: the reason is not "chip".
  damaged = good;
  damaged[0x0C] = 0;
  CHECK(end(damaged, good) == "accepted fetching failed hash");
  CHECK(end(good.substr(0, 4999), good) == "accepted fetching failed size");
  CHECK(end(good + "x", good) == "accepted fetching failed size");
  // A server that never stops does not write into what lies behind the slot.
  CHECK(end(good + std::string(50000, 'x'), good) == "accepted fetching failed size" && !p.board.isRuleBroken);
  const std::string other = programFile(0, 0, 199, kNewElf, 5000);
  CHECK(end(other, other) == "accepted fetching failed chip" && p.board.slot.empty());
  const std::string newer = programFile(9, 100, 199, kNewElf, 5000);
  CHECK(end(newer, newer) == "accepted fetching failed version");
  CHECK(end("not a program", "not a program") == "accepted fetching failed chip");
  CHECK(end(good, good, [](Download& d) { d.works = false; }) == "accepted fetching failed download");
  CHECK(end(good, good, [](Download& d) { d.breaks = true; d.stopsAt = 3000; }) == "accepted fetching failed download");
  p.board.canStore = false;
  CHECK(end(good, good) == "accepted fetching failed storage");
  p.board.canStore = true;
  p.board.canEnd = false;
  CHECK(end(good, good) == "accepted fetching failed storage");
  p.board.canEnd = true;
  p.board.canBegin = false;
  JobText full(good);
  full.n = std::to_string(n++);
  CHECK(p.verdict(full, "fe") == "accepted failed storage");
  p.board.canBegin = true;
  JobText job(good);
  for (const char* url : {"http://10.0.1.5/x", "https://", "", "https://a b"}) {
    job.url = url;
    job.n = std::to_string(n++);
    p.load(job.text(), std::to_string(id));
    p.run(100);
    CHECK(p.replies(std::to_string(id++)) == "accepted failed download");
  }
  job.url = "https://" + std::string(300, 'a');
  job.n = std::to_string(n++);
  p.load(job.text(), "ff");
  p.run(100);
  CHECK(p.replies("ff") == "accepted failed download");
  CHECK(end(good, good) == "accepted fetching ready");
}

TEST(a_download_that_stands_still_ends_after_a_minute) {
  Plant p;
  p.begin();
  p.run(200);
  Download d;
  d.file = p.file;
  d.stops = true;
  d.stopsAt = 2000;
  p.board.downloads[kUrl] = d;
  const std::string again = p.load(JobText(p.file).text());
  p.run(59000);
  // At once, after a second because of the progress, then every ten seconds.
  CHECK(p.said("reply/b21c").size() >= 7 && p.said("reply/b21c").size() <= 8);
  CHECK(has(p.said("reply/b21c").back(), "\"done\":2000,"));
  // Meanwhile another job is refused, and the same one is no new job.
  JobText other(p.file);
  other.n = "43";
  p.load(other.text(), "aa");
  p.command("load", again);
  p.run(100);
  CHECK(p.replies("aa") == "refused busy");
  CHECK(p.said("reply/b21c").back() == R"({"v":1,"id":"b21c","state":"fetching","done":2000,"size":5000})");
  p.restart("c0", "b21c");
  p.run(100);
  CHECK(p.replies("c0") == "refused load");
  p.run(3000);
  CHECK(p.said("reply/b21c").back() == R"({"v":1,"id":"b21c","state":"failed","why":"download"})");
  CHECK(p.verdict(other, "ab") == "accepted fetching ready");
}

TEST(a_download_that_drips_ends_with_the_time_of_the_job) {
  Plant p;
  p.begin();
  p.run(200);
  Download d;
  d.file = p.file;
  d.pause = 50000;
  d.atOnce = 1;
  p.board.downloads[kUrl] = d;
  p.load(JobText(p.file).text());
  // Ten minutes were allowed.
  p.run(590000);
  CHECK(has(p.said("reply/b21c").back(), "\"fetching\""));
  p.run(12000);
  CHECK(p.said("reply/b21c").back() == R"({"v":1,"id":"b21c","state":"failed","why":"download"})");
  CHECK(p.board.log.back() == "drop");
  JobText next(p.file);
  next.n = "43";
  next.until = "1798001600";
  CHECK(p.verdict(next, "a2") == "accepted fetching ready");
}

TEST(a_flood_of_jobs_leaves_the_time_to_the_machine) {
  Plant p;
  p.board.signatureTime = 800;
  p.begin();
  p.run(200);
  const SigningKey foreign;
  const std::string text = p.load(JobText(p.file).text(), "f0", foreign);
  const uint32_t start = p.board.tick;
  uint32_t longest = 0;
  for (int i = 0; i < 6000; ++i) {
    if (i % 5 == 0) p.command("load", text);
    const uint32_t before = p.board.tick;
    p.run(10);
    longest = p.board.tick - before > longest ? p.board.tick - before : longest;
  }
  const uint32_t all = p.board.tick - start;
  CHECK(p.board.signatureChecks > 3 && p.board.signatureChecks * 8000u <= all + 8000u);
  // Never two checks in one turn.
  CHECK(longest <= 810 && p.node->isOnline());
  CHECK(has(p.replies("f0"), "refused signature") && has(p.replies("f0"), "refused busy"));
  // The right job gets through as soon as the flood ends, and does not have to wait for itself.
  p.board.time = 1798000100;  // run() has counted a second for each short call.
  p.run(9000);
  CHECK(p.verdict(JobText(p.file), "a1") == "accepted fetching ready");
  JobText next(p.file);
  next.n = "43";
  CHECK(p.verdict(next, "a2") == "accepted fetching ready");
}

TEST(progress_comes_once_a_second) {
  Plant p;
  p.file = programFile(9, 0, 199, kNewElf, 400000);
  p.board.readAtOnce = 40;
  p.begin();
  p.run(3000);
  p.offer();
  p.load(JobText(p.file).text());
  p.run(15000);
  const auto replies = p.said("reply/b21c");
  CHECK(replies.size() > 4 && replies.size() < 18 && has(replies.back(), "ready"));
}

TEST(a_ready_job_waits_and_a_new_one_takes_its_place) {
  Plant p;
  p.begin();
  p.run(200);
  const JobText job(p.file);
  CHECK(p.verdict(job, "a1") == "accepted fetching ready");
  p.load(job.text(), "a1");
  p.run(100);
  CHECK(p.replies("a1") == "accepted fetching ready ready");
  p.restart("c1", "ffff");
  p.run(100);
  CHECK(p.replies("c1") == "refused load");
  // A refused job does not throw the ready one out.
  CHECK(p.verdict(job, "a2") == "refused replayed");
  JobText next(p.file);
  next.n = "43";
  CHECK(p.verdict(next, "a3") == "accepted fetching ready");
  p.restart("c2", "a1", "43");
  p.run(100);
  CHECK(p.replies("c2") == "refused load" && p.board.log.back() == "end");
  // When its time is over, it is gone.
  p.board.time += 1000;
  p.restart("c3", "a3", "43");
  p.restart("c4", "a3", "43");
  p.run(100);
  CHECK(p.replies("c3") == "refused expired" && p.replies("c4") == "refused load");
}

TEST(setting_the_clock_back_gives_no_more_time) {
  Plant p;
  p.begin();
  p.run(200);
  CHECK(p.verdict(JobText(p.file), "a1") == "accepted fetching ready");
  // Ten minutes were allowed.
  p.run(601000);
  p.board.time -= 5000;
  p.restart("c1", "a1");
  p.run(100);
  CHECK(p.replies("c1") == "refused expired");
  // The clock is lost while a program waits.
  p.boot();
  p.begin();
  p.run(200);
  JobText next(p.file);
  next.n = "43";
  next.until = "1799000000";
  CHECK(p.verdict(next, "a2") == "accepted fetching ready");
  p.board.knowsTime = false;
  p.restart("c2", "a2", "43");
  p.run(100);
  CHECK(p.replies("c2") == "refused expired");
}

TEST(what_happened_without_a_connection_is_told_later) {
  Plant p;
  p.begin();
  p.run(200);
  p.offer();
  p.load(JobText(p.file).text());
  p.run(20);
  p.board.cut();
  p.board.isReachable = false;
  p.run(1000);
  const size_t before = p.board.broker.published.size();
  p.board.isReachable = true;
  p.run(5000);
  CHECK(p.board.broker.published[before].topic == "otc/v1/dolum-1/status");
  CHECK(has(p.replies(), "ready") && p.board.slot == p.file);
  // The last word was sent, but the broker never got it.
  p.board.broker.confirms = false;
  p.restart("c1", "ffff");
  p.run(100);
  CHECK(p.replies("c1") == "refused load");
  p.run(10000);
  CHECK(p.board.broker.published.back().isRepetition || p.replies("c1") == "refused load refused load");
  p.board.cut();
  p.board.broker.confirms = true;
  p.run(5000);
  CHECK(p.replies("c1") == "refused load refused load refused load");
  p.run(30000);
  CHECK(p.replies("c1") == "refused load refused load refused load");
}

TEST(without_confirmations_the_connection_is_made_anew) {
  Plant p;
  p.board.broker.confirms = false;
  p.begin();
  p.run(9000);
  CHECK(p.said("status").size() == 1);
  p.run(2000);
  CHECK(p.said("status").size() == 2 && p.board.openings == 1);
  p.run(12000);
  CHECK(p.board.openings == 2);
}

TEST(a_restart_does_not_wait_for_a_lost_connection) {
  for (int when = 0; when < 3; ++when) {
    Plant p;
    p.begin();
    p.run(200);
    CHECK(p.verdict(JobText(p.file), "a1") == "accepted fetching ready");
    p.restart("c1", "a1");
    if (when == 0) p.board.broker.confirms = false;
    p.run(10);
    if (when == 1) p.board.cut();
    if (when == 2) p.board.writeAtOnce = 0;
    p.run(2500);
    CHECK(p.board.log.back() == "restart" && safeCalls == 1);
    // The broker sends the will.
    CHECK(p.board.broker.goodbyes == 0);
  }
}

TEST(a_failed_change_of_the_slot_shows_as_a_return) {
  Plant p;
  p.begin();
  p.run(200);
  p.verdict(JobText(p.file), "a1");
  p.board.canSelect = false;
  p.restart("c1", "a1");
  p.run(500);
  CHECK(p.board.log.back() == "restart");
  p.boot();
  p.begin();
  p.run(200);
  CHECK(has(p.said("status")[0], "\"confirmed\":true,\"returned\":true"));
}

// Loads a program and starts it on trial.
static void startTrial(Plant& p) {
  p.begin();
  p.run(200);
  CHECK(p.verdict(JobText(p.file), "a1") == "accepted fetching ready");
  p.restart("c1", "a1");
  p.run(500);
  memcpy(p.board.facts.elf, kNewElf.data(), 32);
  p.board.facts.onTrial = true;
  p.boot();
}

static void giveUp(Plant& p) {
  memset(p.board.facts.elf, 0x3F, 32);
  p.board.facts.onTrial = false;
  p.boot();
}

TEST(three_minutes_without_a_word_and_the_old_program_returns) {
  for (int how = 0; how < 4; ++how) {
    Plant p;
    startTrial(p);
    if (how == 1) p.board.isConnected = false;
    if (how == 2) p.board.isReachable = false;
    if (how == 3) {
      // The new program was built with a wrong name. It must not keep the board for that.
      p.config.name = "Dolum 1";
      CHECK(!p.node->begin(p.config));
    } else {
      p.begin();
    }
    p.run(179900);
    CHECK(p.board.log.back() != "return" && safeCalls == 0);
    p.run(200);
    CHECK(p.board.log.back() == "return" && safeCalls == 1);
    if (how == 0) CHECK(p.said("status").back() == R"({"v":1,"online":false})");
    giveUp(p);
    p.board.isConnected = p.board.isReachable = true;
    p.config.name = "dolum-1";
    p.begin();
    p.run(200);
    CHECK(has(p.said("status")[0], "\"confirmed\":true,\"returned\":true"));
    // It stays that way until the next load.
    giveUp(p);
    p.begin();
    p.run(200);
    CHECK(has(p.said("status")[0], "\"returned\":true"));
    JobText next(p.file);
    next.n = "43";
    CHECK(p.verdict(next, "a2") == "accepted fetching ready");
    p.restart("c2", "a2", "43");
    p.run(500);
    memcpy(p.board.facts.elf, kNewElf.data(), 32);
    p.board.facts.onTrial = true;
    p.boot();
    p.begin();
    p.run(200);
    CHECK(has(p.said("status")[0], "\"confirmed\":false,\"returned\":false"));
  }
}

TEST(a_program_that_came_by_cable_is_no_return) {
  Plant p;
  startTrial(p);
  memset(p.board.facts.elf, 0x77, 32);
  p.board.facts.onTrial = false;
  p.boot();
  p.begin();
  p.run(200);
  CHECK(has(p.said("status")[0], "\"confirmed\":true,\"returned\":false"));
}

TEST(a_confirmation_that_fails_is_not_claimed) {
  Plant p;
  startTrial(p);
  p.begin();
  p.run(200);
  p.board.canConfirm = false;
  const std::string elf = hexOf(p.board.facts.elf, 32);
  p.confirm("d1", elf);
  p.run(200);
  CHECK(p.replies("d1") == "refused storage" && !p.node->isConfirmed() && p.said("status").size() == 1);
  p.board.canConfirm = true;
  p.confirm("d2", elf);
  p.run(200);
  CHECK(p.replies("d2") == "accepted" && p.node->isConfirmed());
}

// Somebody in the network has heard everything that was ever sent and writes to the board.
TEST(a_word_is_good_for_one_board_one_job_and_one_purpose) {
  Plant p;
  p.begin();
  p.run(200);
  const JobText job(p.file);
  CHECK(p.verdict(job, "a1") == "accepted fetching ready");
  const std::string mac = "34:85:18:00:11:22";
  const std::string elf = hexOf(reinterpret_cast<const uint8_t*>(kNewElf.data()), 32);
  const SigningKey foreign;
  int id = 0x100;
  const auto ask = [&](const char* what, const char* field, const std::string& value, const std::string& text,
                       const SigningKey& by = key()) {
    const std::string now = std::to_string(id++);
    p.send(what, now, field, value, text, by);
    p.run(100);
    return p.replies(now);
  };
  const auto restart = [&](const std::string& text) { return ask("restart", "load", "a1", text); };
  const auto confirm = [&](const std::string& text) { return ask("confirm", "elf", elf, text); };
  const std::string right = "otc1 restart dolum-1 " + mac + " 42";
  CHECK(ask("restart", "load", "a1", right, foreign) == "refused signature");
  for (const std::string& text : {
           "otc1 restart dolum-1 " + mac + " 41", "otc1 restart dolum-1 " + mac + " 43",
           "otc1 restart dolum-2 " + mac + " 42", std::string("otc1 restart dolum-1 34:85:18:00:11:23 42"),
           "otc1 confirm dolum-1 " + mac + " 42 " + elf, right + " ", "otc1 restart dolum-1 " + mac + " 042",
           job.text(), std::string(),
       }) {
    CHECK(restart(text) == "refused signature");
  }
  p.command("restart", R"({"v":1,"id":"b0","load":"a1","sig":""})");
  p.command("restart", R"({"v":1,"id":"b1","load":"a1"})");
  p.command("confirm", "{\"v\":1,\"id\":\"b2\",\"elf\":\"" + elf + "\"}");
  p.run(100);
  CHECK(p.replies("b0") == "refused signature" && p.replies("b1").empty() && p.replies("b2").empty());
  // Also when the time is over: a wrong word does not even throw the program away.
  p.board.time += 1000;
  CHECK(restart("x") == "refused signature" && p.board.log.back() == "end");
  p.board.time -= 1000;
  // None of this has cost the board the program that is ready.
  CHECK(safeCalls == 0 && restart(right) == "accepted" && safeCalls == 1);

  memcpy(p.board.facts.elf, kNewElf.data(), 32);
  p.board.facts.onTrial = true;
  p.boot();
  p.begin();
  p.run(200);
  const std::string good = "otc1 confirm dolum-1 " + mac + " 42 " + elf;
  CHECK(ask("confirm", "elf", elf, good, foreign) == "refused signature");
  // The same program was loaded before, as job 41.
  for (const std::string& text : {
           "otc1 confirm dolum-1 " + mac + " 41 " + elf, "otc1 confirm dolum-2 " + mac + " 42 " + elf,
           "otc1 confirm dolum-1 " + mac + " 42", right,
       }) {
    CHECK(confirm(text) == "refused signature");
  }
  std::string capitals = elf;
  for (char& c : capitals) c = c == 'e' ? 'E' : c;
  CHECK(ask("confirm", "elf", capitals, "otc1 confirm dolum-1 " + mac + " 42 " + capitals) == "refused load");
  CHECK(!p.node->isConfirmed() && confirm(good) == "accepted" && p.node->isConfirmed());
  // A confirmed program gives the same answers.
  CHECK(confirm(good) == "accepted" && confirm(right) == "refused signature");
  // The next job takes the number: what was recorded is worth nothing any more.
  JobText next(p.file);
  next.n = "43";
  CHECK(p.verdict(next, "a2") == "accepted fetching ready");
  CHECK(confirm(good) == "refused signature");
}

// Everything that was ever sent for one load, played again at every later moment.
TEST(recorded_words_do_nothing_after_a_power_cut_a_return_and_a_second_load) {
  Plant p;
  p.begin();
  p.run(200);
  const std::string own = hexOf(p.board.facts.elf, 32);
  const std::string elf = hexOf(reinterpret_cast<const uint8_t*>(kNewElf.data()), 32);
  JobText job(p.file);
  job.until = "1799000000";
  int round = 0x20;
  // The answers to the recorded load, restart and confirmation.
  const auto play = [&] {
    const std::string id = std::to_string(round++);
    p.load(job.text(), "a" + id);
    p.run(100);
    p.restart("b" + id, "a1");
    p.confirm("c" + id, elf);
    p.run(100);
    return p.replies("a" + id) + ", " + p.replies("b" + id) + ", " + p.replies("c" + id);
  };
  CHECK(p.verdict(job, "a1") == "accepted fetching ready");
  // The power goes away while the program is ready: it is gone.
  p.boot();
  p.begin();
  p.run(200);
  CHECK(play() == "refused replayed, refused load, refused load");
  // The next one holds the same program, starts, and nobody confirms it.
  JobText next = job;
  next.n = "43";
  CHECK(p.verdict(next, "a1") == "accepted fetching ready");
  // Even the id is the same again, so only the number in what is signed tells them apart.
  CHECK(play() == "refused replayed, refused signature, refused load" && safeCalls == 0);
  p.restart("d1", "a1", "43");
  p.run(500);
  memcpy(p.board.facts.elf, kNewElf.data(), 32);
  p.board.facts.onTrial = true;
  p.boot();
  p.begin();
  p.run(200);
  CHECK(play() == "refused busy, refused load, refused signature" && !p.node->isConfirmed());
  memset(p.board.facts.elf, 0x3F, 32);
  p.board.facts.onTrial = false;
  p.boot();
  p.begin();
  p.run(200);
  CHECK(play() == "refused replayed, refused load, refused load");
  p.restart("d2", "a1", "43");
  p.confirm("d3", elf, "43");
  p.run(100);
  CHECK(p.replies("d2") == "refused load" && p.replies("d3") == "refused load" && safeCalls == 0);
}

// The board has one hash at a time, and the file needs it.
TEST(a_word_does_not_disturb_a_download) {
  Plant p;
  p.file = programFile(9, 0, 199, kNewElf, 400000);
  p.board.readAtOnce = 40;
  p.begin();
  p.run(3000);
  p.offer();
  p.load(JobText(p.file).text());
  p.run(1000);
  const std::string own = hexOf(p.board.facts.elf, 32);
  const int checks = p.board.signatureChecks;
  p.confirm("d1", own);
  p.restart("c1", "b21c");
  p.run(200);
  CHECK(p.replies("d1") == "refused busy" && p.replies("c1") == "refused load");
  CHECK(p.board.signatureChecks == checks);
  p.run(15000);
  CHECK(has(p.replies(), "ready"));
}

// Also with a word that was right once: a confirmation stays right until the next load.
TEST(a_flood_of_words_leaves_the_time_to_the_machine) {
  for (const bool isRight : {false, true}) {
    Plant p;
    startTrial(p);
    p.begin();
    p.run(200);
    const std::string elf = hexOf(p.board.facts.elf, 32);
    if (isRight) {
      p.confirm("d0", elf);
      p.run(200);
    }
    p.board.signatureTime = 800;
    const int before = p.board.signatureChecks;
    const uint32_t start = p.board.tick;
    uint32_t longest = 0;
    for (int i = 0; i < 6000; ++i) {
      if (i % 5 == 0) p.confirm("f0", elf, isRight ? "42" : "41");
      const uint32_t now = p.board.tick;
      p.run(10);
      longest = p.board.tick - now > longest ? p.board.tick - now : longest;
    }
    const uint32_t checks = static_cast<uint32_t>(p.board.signatureChecks - before);
    CHECK(checks > 3 && checks * 8000u <= p.board.tick - start + 8000u && longest <= 810);
    CHECK(has(p.replies("f0"), isRight ? "accepted" : "refused signature") && has(p.replies("f0"), "refused busy"));
    // The right word gets through as soon as the flood ends.
    p.run(9000);
    p.confirm("d1", elf);
    p.run(1000);
    CHECK(p.replies("d1") == "accepted" && p.node->isConfirmed());
  }
}

// Ten times the cost, counted from the end of the check, for all three commands together.
TEST(the_rest_after_a_check_is_as_long_as_the_contract_says) {
  Plant p;
  p.begin();
  p.run(200);
  CHECK(p.verdict(JobText(p.file), "a1") == "accepted fetching ready");
  p.board.signatureTime = 800;
  const std::string own = hexOf(p.board.facts.elf, 32);
  p.confirm("d1", own, "41");
  p.run(10);
  CHECK(p.replies("d1").empty() || p.replies("d1") == "refused signature");
  p.run(7900);
  p.confirm("d2", own);
  p.restart("c1", "a1");
  JobText next(p.file);
  next.n = "43";
  p.load(next.text(), "a2");
  p.run(50);
  CHECK(p.replies("d2") == "refused busy" && p.replies("c1") == "refused busy" && p.replies("a2") == "refused busy");
  // The program is still there: whoever has recorded this order can send it again.
  p.run(200);
  CHECK(safeCalls == 0);
  p.restart("c1", "a1");
  p.run(200);
  CHECK(p.replies("c1") == "refused busy accepted" && safeCalls == 1);
}

TEST(the_letters_of_the_address_are_always_small_in_what_is_signed) {
  Plant p;
  strcpy_s(p.board.facts.mac, "5C:CF:7F:00:33:44");
  p.begin();
  p.run(200);
  JobText job(p.file);
  job.mac = "5C:CF:7F:00:33:44";
  CHECK(p.verdict(job, "a1") == "accepted fetching ready");
  p.send("restart", "c1", "load", "a1", "otc1 restart dolum-1 5C:CF:7F:00:33:44 42");
  p.run(100);
  CHECK(p.replies("c1") == "refused signature");
  p.send("restart", "c2", "load", "a1", "otc1 restart dolum-1 5c:cf:7f:00:33:44 42");
  p.run(100);
  CHECK(p.replies("c2") == "accepted");
}

TEST(the_overflow_of_the_milliseconds_changes_nothing) {
  Plant p;
  p.begin();
  p.run(500);
  // To just before the overflow. The connection is silent meanwhile, so it is made anew.
  p.board.tick = 0xFFFFFFFFu - 5000;
  p.run(35000);
  const size_t health = p.said("health").size();
  p.command("pins", R"({"v":1,"id":"7f","every_ms":1000,"for_s":60})");
  p.run(100);
  CHECK(p.replies("7f") == "accepted" && p.node->isOnline());
  const size_t before = p.said("pins").size();
  for (int i = 0; i < 20; ++i) {
    p.board.levels[4] = i % 2;
    p.run(1000);
  }
  CHECK(p.said("pins").size() >= before + 18);
  p.run(60000);
  CHECK(p.said("health").size() >= health + 1 && has(p.said("health").back(), "\"up\":42950"));
  JobText job(p.file);
  CHECK(p.verdict(job, "a1") == "accepted fetching ready");
}

TEST(a_flood_of_commands_is_survived) {
  Plant p;
  p.begin();
  p.run(200);
  for (int i = 0; i < 500; ++i) {
    p.command("pins", "{\"v\":1,\"id\":\"" + std::to_string(i) + "\",\"every_ms\":200,\"for_s\":60}");
  }
  p.run(5000);
  CHECK(p.node->isOnline() && p.board.openings == 1 && !p.board.broker.isBroken);
  CHECK(p.board.broker.confirmed.size() == 500);
  // Still there.
  p.command("pins", R"({"v":1,"id":"abc","every_ms":200,"for_s":60})");
  p.run(100);
  CHECK(p.replies("abc") == "accepted");
}

// --- ESP8266 ---

static std::string smallProgram(char filling) {
  std::string file(9000, filling);
  file[0] = '\xE9';
  file[2] = 2;
  const uint32_t size = 9000;
  memcpy(&file[0x1010], &size, 4);
  return file;
}

TEST(an_esp8266_calculates_its_own_hash) {
  Plant p;
  const auto sha = [](const std::string& f) { return sha256Hex(reinterpret_cast<const uint8_t*>(f.data()), f.size()); };
  strcpy_s(p.board.facts.chip, "esp8266");
  p.board.facts.slot[0] = 0;
  p.board.facts.hasElf = p.board.facts.canReturn = false;
  const std::string old = smallProgram('a');
  p.board.running = old + "rest of the flash";
  p.begin();
  p.run(200);
  CHECK(has(p.said("status")[0], sha(old)) && has(p.said("status")[0], "\"confirmed\":true"));

  p.file = smallProgram('b');
  JobText job(p.file);
  job.chip = "esp8266";
  CHECK(p.verdict(job, "a1") == "accepted fetching ready");
  p.restart("c1", "a1");
  p.run(500);
  CHECK(p.board.log.back() == "restart");
  // The core has written another flash mode into the third byte.
  p.board.running = p.file;
  p.board.running[2] = 0;
  p.boot();
  p.begin();
  p.run(200);
  CHECK(has(p.said("status")[0], sha(p.file)) && has(p.said("status")[0], "\"confirmed\":true,\"returned\":false"));
  p.confirm("d1", sha(p.file));
  p.run(100);
  CHECK(p.replies("d1") == "accepted");
  p.run(200000);
  CHECK(p.board.log.back() != "return");

  // Then a third program comes by cable.
  p.board.running = smallProgram('c');
  p.boot();
  p.begin();
  p.run(200);
  CHECK(has(p.said("status")[0], sha(p.board.running)));

  // The new program was never copied: the board says what runs, and claims no return.
  p.board.running = old;
  JobText next(p.file);
  next.chip = "esp8266";
  next.n = "43";
  p.verdict(next, "a2");
  p.restart("c2", "a2", "43");
  p.run(500);
  p.boot();
  p.begin();
  p.run(200);
  CHECK(has(p.said("status")[0], sha(old)) && has(p.said("status")[0], "\"returned\":false"));

  // A length that lies gives no value instead of a wrong one.
  const uint32_t wrong = 0xFFFFFFFF;
  memcpy(&p.board.running[0x1010], &wrong, 4);
  p.boot();
  p.begin();
  p.run(200);
  CHECK(!has(p.said("status")[0], "\"elf\""));
}

// The bootloader copies the new program at the start, but the order for that does not survive a
// power cut. Then the old program runs, which may have come over the network itself.
TEST(an_esp8266_knows_itself_when_nothing_was_copied) {
  Plant p;
  const auto sha = [](const std::string& f) { return sha256Hex(reinterpret_cast<const uint8_t*>(f.data()), f.size()); };
  const auto load = [&](const std::string& file, const char* n, const char* id) {
    p.file = file;
    JobText job(file);
    job.chip = "esp8266";
    job.n = n;
    CHECK(p.verdict(job, id) == "accepted fetching ready");
    p.restart("cc", id, n);
    p.run(500);
    CHECK(p.board.log.back() == "restart");
  };
  const auto start = [&](const std::string& running) {
    p.board.running = running;
    p.boot();
    p.begin();
    p.run(200);
    return p.said("status")[0];
  };
  strcpy_s(p.board.facts.chip, "esp8266");
  p.board.facts.slot[0] = 0;
  p.board.facts.hasElf = p.board.facts.canReturn = false;
  start(smallProgram('a'));
  const std::string first = smallProgram('b');
  std::string firstInFlash = first;
  firstInFlash[2] = 0;
  load(first, "43", "a1");
  CHECK(has(start(firstInFlash), sha(first)));

  const std::string second = smallProgram('c');
  std::string secondInFlash = second;
  secondInFlash[2] = 0;
  load(second, "44", "a2");
  // Twice: what was found out has to be remembered too.
  for (int i = 0; i < 2; ++i) CHECK(has(start(firstInFlash), sha(first)));
  load(second, "45", "a3");
  CHECK(has(start(secondInFlash), sha(second)));
  const std::string byCable = smallProgram('d');
  CHECK(has(start(byCable), sha(byCable)));
}
