#include "node.h"

#include <cstring>

#include "image.h"
#include "json_reader.h"
#include "text.h"

namespace otc {

namespace {

constexpr char kGone[] = "{\"v\":1,\"online\":false}";
constexpr uint64_t kRepeatAfter = 10000;
// How long an answer to cmd/restart may take before the board restarts anyway.
constexpr uint64_t kAnswerTime = 2000;
constexpr uint32_t kGoodbyeTime = 2000;
constexpr uint32_t kLookPause = 50;

std::string_view word(Reset reset) {
  switch (reset) {
    case Reset::PowerOn:
      return "power_on";
    case Reset::External:
      return "external";
    case Reset::Software:
      return "software";
    case Reset::Panic:
      return "panic";
    case Reset::InterruptWatchdog:
      return "int_wdt";
    case Reset::TaskWatchdog:
      return "task_wdt";
    case Reset::Watchdog:
      return "wdt";
    case Reset::DeepSleep:
      return "deep_sleep";
    case Reset::Brownout:
      return "brownout";
    case Reset::PowerGlitch:
      return "power_glitch";
    case Reset::CpuLockup:
      return "cpu_lockup";
    case Reset::Unknown:
      break;
  }
  return "unknown";
}

// The fields of the commands. A command that has one of them twice, or not all that it needs,
// is not carried out.
struct Command {
  enum : unsigned {
    kVersion = 1, kId = 2, kJob = 4, kSignature = 8, kLoad = 16, kElf = 32, kEvery = 64,
    kDuration = 128,
  };
  std::string_view id;
  std::string_view job;
  std::string_view signature;
  std::string_view load;
  std::string_view elf;
  uint64_t every = 0;
  uint64_t duration = 0;

  bool read(const MqttPacket& message, unsigned needed) {
    JsonReader json(message.text, message.size);
    unsigned seen = 0;
    bool isRight = true;
    uint64_t version = 0;
    std::string_view name;
    while (isRight && json.nextField(name)) {
      unsigned field = 0;
      if (name == "v") {
        field = kVersion;
        json.readNumber(version);
      } else if (name == "id") {
        field = kId;
        json.readText(id);
      } else if (name == "job") {
        field = kJob;
        json.readText(job);
      } else if (name == "sig") {
        field = kSignature;
        json.readText(signature);
      } else if (name == "load") {
        field = kLoad;
        json.readText(load);
      } else if (name == "elf") {
        field = kElf;
        json.readText(elf);
      } else if (name == "every_ms") {
        field = kEvery;
        json.readNumber(every);
      } else if (name == "for_s") {
        field = kDuration;
        json.readNumber(duration);
      } else {
        json.skipValue();
      }
      isRight = !(seen & field);
      seen |= field;
    }
    return isRight && json.isComplete() && (seen & needed) == needed && version == 1 && isId(id);
  }
};

}  // namespace

Node::Node(Board& board, const Pace& pace)
    : board_(board), pace_(pace), memory_(board), loader_(board, memory_), client_(board) {}

// --- Pins ---

bool Node::add(const PinList::Pin& pin) {
  if (pins_.add(pin)) return true;
  problem_ = "a pin was not added: named twice, too many, or too much text for one report";
  return false;
}

bool Node::addOwn(uint8_t pin, PinList::Pin& description) {
  char address[25] = "";
  board_.pinName(pin, address, sizeof address);
  description.address = address;
  description.number = pin;
  return add(description);
}

bool Node::input(uint8_t pin, const char* name) {
  PinList::Pin p;
  p.direction = Direction::In;
  p.source = PinList::Source::Level;
  p.name = name;
  return addOwn(pin, p);
}

bool Node::output(uint8_t pin, const char* name) {
  PinList::Pin p;
  p.direction = Direction::Out;
  p.source = PinList::Source::Written;
  p.name = name;
  return addOwn(pin, p);
}

bool Node::analog(uint8_t pin, const char* name) {
  PinList::Pin p;
  p.direction = Direction::In;
  p.source = PinList::Source::Analog;
  p.isAnalog = true;
  p.name = name;
  p.unit = board_.analogUnit(pin);
  return addOwn(pin, p);
}

bool Node::used(uint8_t pin, const char* function) {
  PinList::Pin p;
  p.function = function;
  return addOwn(pin, p);
}

bool Node::external(const char* address, Direction direction, const char* name, const char* unit) {
  PinList::Pin p;
  p.address = address;
  p.direction = direction;
  p.source = PinList::Source::Told;
  p.name = name;
  if (unit) p.unit = unit;
  p.isAnalog = unit != nullptr;
  return add(p);
}

bool Node::write(uint8_t pin, bool level) {
  if (!pins_.setWritten(pin, level)) {
    problem_ = "write() was called for a pin that output() has not named";
    return false;
  }
  board_.writeLevel(pin, level);
  return true;
}

bool Node::tell(const char* address, double value) { return pins_.setTold(address, true, value); }

bool Node::tellNothing(const char* address) { return pins_.setTold(address, false, 0); }

// --- Beginning ---

bool Node::topic(char (&out)[kTopicSize], const char* tail) const {
  constexpr char kHead[] = "otc/v1/";
  const size_t nameSize = strlen(name_);
  const size_t tailSize = strlen(tail);
  if (sizeof kHead - 1 + nameSize + tailSize >= kTopicSize) return false;
  char* at = out;
  memcpy(at, kHead, sizeof kHead - 1);
  at += sizeof kHead - 1;
  memcpy(at, name_, nameSize);
  at += nameSize;
  memcpy(at, tail, tailSize + 1);
  return true;
}

bool Node::readConfig(const Config& config) {
  const auto wrong = [this](const char* problem) {
    problem_ = problem;
    return false;
  };
  if (!config.name || !isNodeName(config.name)) {
    return wrong("the name needs 1 to 32 lower case letters, digits or '-'");
  }
  if (!config.broker || !config.broker[0] || config.port == 0) return wrong("no MQTT broker is set");
  if (config.password && strlen(config.password) > kMaxPassword) {
    return wrong("the password is longer than 64 characters");
  }
  MqttAccount account;
  if (config.brokerCertificate) {
    if (!readHex(config.brokerCertificate, brokerCertificate_, kHashSize)) {
      return wrong("the certificate of the broker needs 64 hexadecimal digits");
    }
    account.broker.certificate = brokerCertificate_;
  }
  Trust trust;
  if (config.loadKey || config.loadCertificate) {
    trust.isKnown = config.loadKey && config.loadCertificate &&
                    readHex(config.loadKey, trust.key, kKeySize) && trust.key[0] == 4 &&
                    readHex(config.loadCertificate, trust.certificate, kHashSize);
    if (!trust.isKnown) return wrong("the key or the certificate for loads is wrong");
  }
  if (config.project) copyText(facts_.project, sizeof facts_.project, config.project);
  if (config.version) copyText(facts_.version, sizeof facts_.version, config.version);
  name_ = config.name;
  topic(willTopic_, "/status");
  topic(filter_, "/cmd/#");
  account.broker.host = config.broker;
  account.broker.port = config.port;
  account.client = name_;
  account.user = config.password ? name_ : nullptr;
  account.password = config.password;
  account.willTopic = willTopic_;
  account.willText = kGone;
  account.filter = filter_;
  client_.begin(account);
  loader_.begin(name_, facts_, trust);
  return true;
}

// The hash of the program file on an ESP8266, calculated from the flash.
bool Node::hashOwnProgram(bool isModeGiven, uint8_t mode) {
  uint8_t piece[256];
  // The build tool writes the size of the file to this place.
  if (!board_.readRunningProgram(0x1010, piece, 4)) return false;
  const uint32_t size = piece[0] | static_cast<uint32_t>(piece[1]) << 8 |
                        static_cast<uint32_t>(piece[2]) << 16 | static_cast<uint32_t>(piece[3]) << 24;
  constexpr uint32_t kLargest = 16u << 20;
  if (size <= 0x1018 || size > kLargest) return false;
  board_.beginHash();
  for (uint32_t at = 0; at < size;) {
    const uint32_t here = size - at < sizeof piece ? size - at : static_cast<uint32_t>(sizeof piece);
    if (!board_.readRunningProgram(at, piece, here)) return false;
    if (at == 0 && isModeGiven) piece[2] = mode;
    board_.addToHash(piece, here);
    at += here;
    if (at % 0x10000 == 0) board_.feedWatchdog();
  }
  board_.endHash(facts_.elf);
  return true;
}

void Node::findOwnHash() {
  if (facts_.hasElf || std::string_view(facts_.chip) != "esp8266") return;
  Memory::Content& content = memory_.content;
  if (content.hasFileMode) {
    facts_.hasElf = hashOwnProgram(true, content.fileMode);
    if (!facts_.hasElf || memcmp(facts_.elf, content.loaded, kHashSize) == 0) return;
    if (content.hasBeforeMode) {
      facts_.hasElf = hashOwnProgram(true, content.beforeMode);
      if (!facts_.hasElf) return;
      if (memcmp(facts_.elf, content.before, kHashSize) == 0) {
        // The power went away before the bootloader had begun to copy: nothing has changed.
        memcpy(content.loaded, content.before, kHashSize);
        content.fileMode = content.beforeMode;
        content.hasBeforeMode = false;
        memory_.save();
        return;
      }
    }
    // Another program came by cable since then.
    content.hasFileMode = false;
    content.hasBeforeMode = false;
    memory_.save();
  }
  facts_.hasElf = hashOwnProgram(false, 0);
}

// What became of the last load? The running program tells.
void Node::judgeLastLoad() {
  Memory::Content& content = memory_.content;
  const auto runs = [&](const uint8_t* elf) {
    return facts_.hasElf && memcmp(facts_.elf, elf, kHashSize) == 0;
  };
  if (content.isLoadOpen && !facts_.onTrial) {
    content.isLoadOpen = false;
    content.hasReturned = facts_.canReturn && !runs(content.loaded) && runs(content.before);
    memory_.save();
  }
  hasReturned_ = content.hasReturned && runs(content.before);
}

bool Node::begin(const Config& config) {
  if (hasBegun_) return isRunning_;
  hasBegun_ = true;
  board_.startWatchdog();
  board_.describe(facts_);
  if (!memory_.load()) problem_ = "the memory for load jobs cannot be read; every load is refused";
  findOwnHash();
  judgeLastLoad();
  isRunning_ = readConfig(config);
  return isRunning_;
}

const char* Node::problem() const {
  if (problem_[0] || !isRunning_) return problem_;
  switch (client_.trouble()) {
    case MqttTrouble::None:
      break;
    case MqttTrouble::NoNetwork:
      return "no network";
    case MqttTrouble::Unreachable:
      return "the MQTT broker cannot be reached, or shows another certificate";
    case MqttTrouble::NoAnswer:
      return "the MQTT broker does not answer";
    case MqttTrouble::Refused:
      return "the MQTT broker refuses the name or the password";
    case MqttTrouble::NotSubscribed:
      return "the MQTT broker does not let this account listen to its commands";
    case MqttTrouble::NotMqtt:
      return "the broker does not speak MQTT 3.1.1";
    case MqttTrouble::Lost:
      return "the connection to the MQTT broker was lost";
  }
  return "";
}

// --- The loop ---

// Milliseconds since the start, without the overflow after 49.7 days.
uint64_t Node::now() {
  const uint32_t tick = board_.milliseconds();
  time_ += static_cast<uint32_t>(tick - lastTick_);
  lastTick_ = tick;
  return time_;
}

void Node::loop() {
  if (!hasBegun_ || isOver_) return;
  board_.feedWatchdog();
  const uint64_t time = now();
  if (isRunning_) {
    client_.poll(time, *this);
    if (client_.isOnline()) {
      if (client_.session() != session_) greet();
      send(time);
      client_.flush(time);
    }
    // A request for live pins ends with its connection.
    if (wasOnline_ && !client_.isOnline()) isLive_ = false;
    wasOnline_ = client_.isOnline();
    if (wanted_ == Restart::None) loader_.poll(time);
  }
  // Also without a network, and also when the new program has a wrong configuration.
  if (facts_.onTrial && time >= pace_.trial) wanted_ = Restart::OldProgram;
  if (wanted_ == Restart::None) return;
  const bool canWait = wanted_ == Restart::NewProgram && client_.isOnline() && hasOpenReplies() &&
                       time - wantedAt_ < kAnswerTime;
  if (!canWait) restart(wanted_);
}

// A new connection: the broker knows nothing of the one before.
void Node::greet() {
  session_ = client_.session();
  hasGreeted_ = false;
  isStatusDue_ = isHealthDue_ = isReportDue_ = true;
  status_ = health_ = Watched();
  for (PendingReply& pending : replies_) {
    pending.mail = Watched();
    // Old progress interests nobody; an old "ready" does.
    if (pending.reply.answer == Answer::Fetching) pending.isUsed = false;
  }
}

void Node::send(uint64_t time) {
  if (time >= healthAt_) isHealthDue_ = true;
  if (time >= reportAt_) isReportDue_ = true;
  if (!hasGreeted_) {
    if (!sendStatus(time)) return;
    hasGreeted_ = true;
  }
  if (!sendReplies(time)) return;
  Reply news;
  if (hasReplyRoom() && loader_.news(news, time)) {
    answer(news);
    if (!sendReplies(time)) return;
  }
  // After the restart was ordered the only status that may follow is the goodbye.
  if (wanted_ != Restart::None) return;
  if (!sendStatus(time) || !sendHealth(time)) return;
  sendPins(time);
}

// Whether a watched message has to go out now, for the first time or again.
bool Node::mustSend(Watched& mail, uint64_t time) {
  if (!mail.isSent) return true;
  if (mail.id == 0 || time - mail.sentAt < kRepeatAfter) return false;
  if (!mail.isRepeated) return true;
  client_.drop(time, MqttTrouble::Lost);
  return false;
}

// All of these return false when nothing more can be sent at present.
bool Node::sendReplies(uint64_t time) {
  for (;;) {
    // The oldest first: OTCenter expects "accepted" before "fetching".
    PendingReply* next = nullptr;
    for (PendingReply& pending : replies_) {
      if (!pending.isUsed || !mustSend(pending.mail, time)) continue;
      if (!next || pending.order - next->order > 0x80000000u) next = &pending;
    }
    if (!client_.isOnline()) return false;
    if (!next) return true;
    char head[kTopicSize];
    topic(head, "/reply/");
    char whole[kTopicSize + kMaxId];
    const size_t headSize = strlen(head);
    memcpy(whole, head, headSize);
    copyText(whole + headSize, sizeof whole - headSize, next->reply.id);
    const auto text = [&](JsonWriter& json) { next->reply.write(json); };
    Watched& mail = next->mail;
    if (!client_.publish(whole, 1, false, mail.id, text)) return false;
    mail.isRepeated = mail.isSent;
    mail.isSent = true;
    mail.sentAt = time;
  }
}

bool Node::sendStatus(uint64_t time) {
  // Without a confirmation the present status goes out as a new message.
  if (!isStatusDue_ && !mustSend(status_, time)) return client_.isOnline();
  char address[46] = "";
  board_.address(address, sizeof address);
  char elf[2 * kHashSize];
  writeHex(facts_.elf, kHashSize, elf);
  uint16_t id = 0;
  const auto text = [&](JsonWriter& json) {
    json.beginObject();
    json.number("v", 1);
    json.boolean("online", true);
    json.text("chip", facts_.chip);
    json.text("mac", facts_.mac);
    if (address[0]) json.text("ip", address);
    json.text("lib", kLibraryVersion);
    json.text("project", facts_.project);
    json.text("version", facts_.version);
    if (facts_.hasElf) json.text("elf", std::string_view(elf, sizeof elf));
    if (facts_.slot[0]) json.text("slot", facts_.slot);
    if (facts_.revision >= 0) json.number("rev", facts_.revision);
    json.boolean("confirmed", !facts_.onTrial);
    json.boolean("returned", hasReturned_);
    json.endObject();
  };
  if (!client_.publish(willTopic_, 1, true, id, text)) return false;
  status_ = {id, true, !isStatusDue_, time};
  isStatusDue_ = false;
  return true;
}

bool Node::sendHealth(uint64_t time) {
  if (!isHealthDue_ && !mustSend(health_, time)) return client_.isOnline();
  char out[kTopicSize];
  topic(out, "/health");
  Health health;
  board_.measure(health);
  uint16_t id = 0;
  const auto text = [&](JsonWriter& json) {
    json.beginObject();
    json.number("v", 1);
    json.number("up", static_cast<int64_t>(time / 1000));
    if (health.heap >= 0) json.number("heap", health.heap);
    if (health.heapMinimum >= 0) json.number("heap_min", health.heapMinimum);
    if (health.largestBlock >= 0) json.number("block", health.largestBlock);
    if (health.signal < 0) json.number("rssi", health.signal);
    json.text("reset", word(health.reset));
    json.boolean("crash", health.hasCrashRecord);
    json.endObject();
  };
  if (!client_.publish(out, 1, true, id, text)) return false;
  health_ = {id, true, !isHealthDue_, time};
  isHealthDue_ = false;
  healthAt_ = time + pace_.health;
  return true;
}

bool Node::sendReport(bool isFull) {
  char out[kTopicSize];
  topic(out, "/pins");
  uint16_t id = 0;
  const auto text = [&](JsonWriter& json) {
    json.beginObject();
    json.number("v", 1);
    json.number("seq", static_cast<int64_t>(sequence_ + 1));
    pins_.write(json, isFull);
    json.endObject();
  };
  // A report that did not go out does not use up a number.
  if (!client_.publish(out, 0, false, id, text)) return false;
  ++sequence_;
  pins_.markTold();
  return true;
}

void Node::sendPins(uint64_t time) {
  isLive_ = isLive_ && time < liveUntil_;
  if (isReportDue_) {
    pins_.look(board_);
    if (!sendReport(true)) return;
    isReportDue_ = false;
    reportAt_ = time + pace_.report;
    changesAt_ = time + liveEvery_;
    return;
  }
  if (!isLive_ || time < changesAt_) return;
  pins_.look(board_);
  if (!pins_.hasNews()) {
    changesAt_ = time + kLookPause;
  } else if (sendReport(false)) {
    changesAt_ = time + liveEvery_;
  }
}

// --- Commands ---

void Node::onAcknowledged(uint16_t id) {
  if (status_.id == id) status_.id = 0;
  if (health_.id == id) health_.id = 0;
  for (PendingReply& pending : replies_) {
    if (pending.isUsed && pending.mail.id == id) pending.isUsed = false;
  }
}

void Node::onMessage(const MqttPacket& message) {
  // What the broker had stored is no command of today.
  if (message.isRetained || wanted_ != Restart::None) return;
  const size_t headSize = strlen(filter_) - 1;
  if (message.topic.substr(0, headSize) != std::string_view(filter_, headSize)) return;
  // Something that cannot be answered is not carried out.
  if (!hasReplyRoom()) return;
  const std::string_view command = message.topic.substr(headSize);
  if (command == "pins") {
    onPins(message);
  } else if (command == "load") {
    onLoad(message);
  } else if (command == "restart") {
    onRestart(message);
  } else if (command == "confirm") {
    onConfirm(message);
  }
}

void Node::onPins(const MqttPacket& message) {
  Command command;
  if (!command.read(message, Command::kEvery | Command::kDuration)) return;
  const bool isAllowed = command.every >= 200 && command.every <= 60000 &&
                         command.duration >= 1 && command.duration <= 60;
  if (!isAllowed) return;
  isLive_ = true;
  liveUntil_ = time_ + command.duration * 1000;
  liveEvery_ = static_cast<uint32_t>(command.every);
  isReportDue_ = true;
  answer(Reply::of(command.id, Answer::Accepted));
}

void Node::onLoad(const MqttPacket& message) {
  Command command;
  if (!command.read(message, Command::kJob | Command::kSignature)) return;
  // The text lies in the buffer of the message, which may be changed.
  char* job = message.text + (command.job.data() - message.text);
  answer(loader_.take(command.id, job, command.job.size(), command.signature, facts_.onTrial,
                      time_));
}

void Node::onRestart(const MqttPacket& message) {
  Command command;
  if (!command.read(message, Command::kLoad | Command::kSignature)) return;
  const Why why = loader_.release(command.load, command.signature, time_);
  if (why != Why::None) {
    answer(Reply::of(command.id, Answer::Refused, why));
    return;
  }
  answer(Reply::of(command.id, Answer::Accepted));
  wanted_ = Restart::NewProgram;
  wantedAt_ = time_;
}

void Node::onConfirm(const MqttPacket& message) {
  Command command;
  uint8_t elf[kHashSize];
  if (!command.read(message, Command::kElf | Command::kSignature)) return;
  const bool isOurs = facts_.hasElf && readHash(command.elf, elf) &&
                      memcmp(elf, facts_.elf, kHashSize) == 0;
  const Why why = isOurs ? loader_.mayConfirm(command.elf, command.signature, time_) : Why::Load;
  if (why != Why::None) {
    answer(Reply::of(command.id, Answer::Refused, why));
    return;
  }
  if (facts_.onTrial) {
    if (!board_.confirmProgram()) {
      problem_ = "the chip could not mark the new program as valid";
      answer(Reply::of(command.id, Answer::Refused, Why::Storage));
      return;
    }
    facts_.onTrial = false;
    isStatusDue_ = true;
    memory_.content.isLoadOpen = false;
    memory_.save();
  }
  answer(Reply::of(command.id, Answer::Accepted));
}

bool Node::hasReplyRoom() const {
  for (const PendingReply& pending : replies_) {
    if (!pending.isUsed) return true;
  }
  return false;
}

void Node::answer(const Reply& reply) {
  for (PendingReply& pending : replies_) {
    if (pending.isUsed) continue;
    pending = PendingReply();
    pending.isUsed = true;
    pending.order = replyOrder_++;
    pending.reply = reply;
    return;
  }
}

bool Node::hasOpenReplies() const {
  for (const PendingReply& pending : replies_) {
    if (pending.isUsed) return true;
  }
  return false;
}

// --- Restart ---

void Node::waitUntilSent(uint32_t milliseconds) {
  const uint64_t end = now() + milliseconds;
  while (client_.isOnline() && (status_.id != 0 || client_.hasUnsent()) && now() < end) {
    client_.poll(time_, *this);
    board_.pause(5);
    board_.feedWatchdog();
  }
}

// Does not give the program another turn: it could switch on again what was made safe.
void Node::restart(Restart kind) {
  isOver_ = true;
  wanted_ = kind;
  if (safeState_) safeState_();
  if (kind == Restart::NewProgram) {
    loader_.noteStart();
    // If this fails the old program starts again, and says that it is the old one.
    board_.selectProgram();
    board_.feedWatchdog();
  }
  if (client_.isOnline()) {
    status_ = Watched();
    const auto text = [](JsonWriter& json) {
      json.beginObject();
      json.number("v", 1);
      json.boolean("online", false);
      json.endObject();
    };
    if (client_.publish(willTopic_, 1, true, status_.id, text)) waitUntilSent(kGoodbyeTime);
    if (client_.isOnline() && status_.id == 0) client_.leave(now());
  }
  board_.closeLink();
  board_.closeDownload();
  if (kind == Restart::OldProgram) {
    board_.returnToOldProgram();
  } else {
    board_.restart();
  }
}

}  // namespace otc
