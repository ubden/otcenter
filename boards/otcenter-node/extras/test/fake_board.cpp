#include "fake_board.h"

#include <cstring>

namespace {

size_t less(size_t a, size_t b) { return a < b ? a : b; }

}  // namespace

// --- Broker ---

std::string FakeBroker::packet(uint8_t first, const std::string& body) {
  std::string out(1, static_cast<char>(first));
  size_t left = body.size();
  do {
    const uint8_t part = left & 0x7F;
    left >>= 7;
    out += static_cast<char>(left > 0 ? part | 0x80 : part);
  } while (left > 0);
  return out + body;
}

std::string FakeBroker::field(const std::string& text) {
  std::string out;
  out += static_cast<char>(text.size() >> 8);
  out += static_cast<char>(text.size());
  return out + text;
}

void FakeBroker::connect() {
  fromBoard_.clear();
  toBoard.clear();
}

void FakeBroker::sendRaw(const std::string& bytes) {
  for (char c : bytes) toBoard.push_back(static_cast<uint8_t>(c));
}

void FakeBroker::send(const std::string& topic, const std::string& text, int qos, bool isKept,
                      uint16_t id) {
  std::string body = field(topic);
  if (qos > 0) {
    if (id == 0) id = nextId_++;
    body += static_cast<char>(id >> 8);
    body += static_cast<char>(id);
  }
  sendRaw(packet(static_cast<uint8_t>(0x30 | qos << 1 | (isKept ? 1 : 0)), body + text));
}

void FakeBroker::take(const uint8_t* bytes, size_t size) {
  fromBoard_.append(reinterpret_cast<const char*>(bytes), size);
  for (;;) {
    size_t length = 0;
    size_t at = 1;
    for (int shift = 0;; shift += 7) {
      if (at >= fromBoard_.size()) return;
      const uint8_t byte = static_cast<uint8_t>(fromBoard_[at++]);
      length |= static_cast<size_t>(byte & 0x7F) << shift;
      if (!(byte & 0x80)) {
        // The shortest form is the only one that every broker takes.
        if (byte == 0 && shift > 0) isBroken = true;
        break;
      }
    }
    if (fromBoard_.size() < at + length) return;
    handle(static_cast<uint8_t>(fromBoard_[0]), fromBoard_.substr(at, length));
    fromBoard_.erase(0, at + length);
  }
}

void FakeBroker::handle(uint8_t first, const std::string& body) {
  const auto number = [&](size_t at) {
    return static_cast<uint16_t>(static_cast<uint8_t>(body[at]) << 8 | static_cast<uint8_t>(body[at + 1]));
  };
  if (first == 0x10) {
    ++hellos;
    lastHello = body;
    if (answersHello) sendRaw(std::string("\x20\x02\x00", 3) + static_cast<char>(code));
  } else if (first == 0x82) {
    ++subscriptions;
    if (answersSubscription) sendRaw(packet(0x90, body.substr(0, 2) + static_cast<char>(granted)));
  } else if (first >> 4 == 3) {
    Published p;
    p.qos = first >> 1 & 3;
    p.isKept = first & 1;
    p.isRepetition = first & 8;
    size_t at = 2u + number(0);
    p.topic = body.substr(2, number(0));
    if (p.qos > 0) {
      p.id = number(at);
      at += 2;
      if (confirms) sendRaw(packet(0x40, body.substr(at - 2, 2)));
    }
    p.text = body.substr(at);
    published.push_back(p);
  } else if (first == 0x40 && body.size() == 2) {
    confirmed.push_back(number(0));
  } else if (first == 0xC0 && body.empty()) {
    ++pings;
    if (answersPing) sendRaw(packet(0xD0, ""));
  } else if (first == 0xE0 && body.empty()) {
    ++goodbyes;
  } else {
    isBroken = true;
  }
}

// --- Board ---

FakeBoard::FakeBoard() {
  otc::Facts f;
  strcpy_s(f.chip, "esp32s3");
  strcpy_s(f.mac, "34:85:18:00:11:22");
  strcpy_s(f.project, "dolum-olcum");
  strcpy_s(f.version, "1.4.0");
  strcpy_s(f.slot, "ota_0");
  f.revision = 2;
  f.hasElf = true;
  memset(f.elf, 0x3F, sizeof f.elf);
  f.canReturn = true;
  facts = f;
  health.heap = 182000;
  health.heapMinimum = 141000;
  health.largestBlock = 110000;
  health.signal = -61;
  health.reset = otc::Reset::PowerOn;
}

bool FakeBoard::utc(int64_t& seconds) {
  if (knowsTime) seconds = time;
  return knowsTime;
}

void FakeBoard::random(uint8_t* out, size_t size) {
  for (size_t i = 0; i < size; ++i) {
    chance_ = chance_ * 1103515245u + 12345u;
    out[i] = static_cast<uint8_t>(chance_ >> 16);
  }
}

void FakeBoard::pause(uint32_t milliseconds) { tick += milliseconds; }

void FakeBoard::openLink(const otc::LinkTarget&) {
  ++openings;
  broker.connect();
  refused.clear();
  isOpen = isReachable;
}

otc::LinkState FakeBoard::linkState() {
  if (isOpening) return otc::LinkState::Opening;
  return isOpen ? otc::LinkState::Open : otc::LinkState::Closed;
}

int FakeBoard::readLink(uint8_t* out, size_t capacity) {
  if (!isOpen) return -1;
  const size_t size = less(less(capacity, readAtOnce), broker.toBoard.size());
  for (size_t i = 0; i < size; ++i) {
    out[i] = broker.toBoard.front();
    broker.toBoard.pop_front();
  }
  return static_cast<int>(size);
}

int FakeBoard::writeLink(const uint8_t* bytes, size_t size) {
  if (!isOpen) return -1;
  const std::string offered(reinterpret_cast<const char*>(bytes), size);
  if (!refused.empty() && offered != refused) isRuleBroken = true;
  refused.clear();
  if (writeAtOnce == 0) {
    refused = offered;
    return 0;
  }
  const size_t taken = less(size, writeAtOnce);
  broker.take(bytes, taken);
  return static_cast<int>(taken);
}

void FakeBoard::closeLink() { isOpen = false; }

bool FakeBoard::isSigned(const uint8_t key[65], const uint8_t hash[32], const uint8_t signature[64]) {
  tick += signatureTime;
  ++signatureChecks;
  return verifyP256(key, hash, signature);
}

bool FakeBoard::openDownload(const char* url, const uint8_t*) {
  log.push_back("download");
  const auto found = downloads.find(url);
  if (found == downloads.end()) return false;
  download_ = found->second;
  downloads.erase(found);
  downloaded_ = 0;
  pieceAt_ = tick;
  isDownloading_ = true;
  return true;
}

otc::Fetch FakeBoard::readDownload(uint8_t* out, size_t capacity, size_t& size) {
  if (!isDownloading_ || !download_.works) return otc::Fetch::Failed;
  if (download_.stops && downloaded_ >= download_.stopsAt) return otc::Fetch::Waiting;
  if (download_.breaks && downloaded_ >= download_.stopsAt) return otc::Fetch::Failed;
  if (downloaded_ == download_.file.size()) return otc::Fetch::End;
  if (tick - pieceAt_ < download_.pause) return otc::Fetch::Waiting;
  pieceAt_ = tick;
  ++tick;
  size_t here = less(less(capacity, readAtOnce), download_.file.size() - downloaded_);
  here = less(here, download_.atOnce);
  if (download_.stops || download_.breaks) here = less(here, download_.stopsAt - downloaded_);
  memcpy(out, download_.file.data() + downloaded_, here);
  downloaded_ += here;
  size = here;
  return otc::Fetch::Data;
}

bool FakeBoard::beginProgram(uint32_t size) {
  announced_ = size;
  log.push_back("begin");
  slot.clear();
  return canBegin;
}

bool FakeBoard::writeProgram(const uint8_t* bytes, size_t size) {
  slot.append(reinterpret_cast<const char*>(bytes), size);
  if (slot.size() > announced_) isRuleBroken = true;
  return canStore;
}

bool FakeBoard::endProgram() {
  log.push_back("end");
  return canEnd;
}

void FakeBoard::dropProgram() { log.push_back("drop"); }

bool FakeBoard::selectProgram() {
  log.push_back("select");
  return canSelect;
}

bool FakeBoard::confirmProgram() {
  log.push_back("confirm");
  return canConfirm;
}

bool FakeBoard::readRunningProgram(uint32_t at, uint8_t* out, size_t size) {
  if (at + size > running.size()) return false;
  memcpy(out, running.data() + at, size);
  return true;
}

otc::Stored FakeBoard::readRecord(uint8_t which, uint8_t* out, size_t size) {
  if (!canReadRecord) return otc::Stored::Failed;
  if (records[which].size() != size) return otc::Stored::Nothing;
  memcpy(out, records[which].data(), size);
  return otc::Stored::Found;
}

bool FakeBoard::writeRecord(uint8_t which, const uint8_t* bytes, size_t size) {
  if (!canWriteRecord) return false;
  records[which].assign(reinterpret_cast<const char*>(bytes), size);
  log.push_back("record");
  return true;
}

void FakeBoard::address(char* out, size_t capacity) { strcpy_s(out, capacity, "10.0.4.17"); }

void FakeBoard::pinName(uint8_t pin, char* out, size_t capacity) {
  sprintf_s(out, capacity, "GPIO%u", pin);
}

int FakeBoard::readLevel(uint8_t pin) {
  const auto found = levels.find(pin);
  return found == levels.end() ? -1 : found->second;
}

bool FakeBoard::readAnalog(uint8_t pin, double& value) {
  const auto found = measured.find(pin);
  if (found == measured.end()) return false;
  value = found->second;
  return true;
}

// --- Helpers ---

std::string hexOf(const uint8_t* bytes, size_t size) {
  std::string out(2 * size, '0');
  for (size_t i = 0; i < size; ++i) sprintf_s(&out[2 * i], 3, "%02x", bytes[i]);
  return out;
}

std::string base64(const std::vector<uint8_t>& bytes) {
  constexpr char kDigits[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  std::string out;
  for (size_t i = 0; i < bytes.size(); i += 3) {
    uint32_t bits = bytes[i] << 16;
    if (i + 1 < bytes.size()) bits |= bytes[i + 1] << 8;
    if (i + 2 < bytes.size()) bits |= bytes[i + 2];
    out += kDigits[bits >> 18];
    out += kDigits[bits >> 12 & 63];
    out += i + 1 < bytes.size() ? kDigits[bits >> 6 & 63] : '=';
    out += i + 2 < bytes.size() ? kDigits[bits & 63] : '=';
  }
  return out;
}

std::string programFile(int chip, int lowest, int highest, const std::string& elf, size_t size) {
  std::string file(size, '\x5A');
  const auto put = [&](size_t at, int value) {
    file[at] = static_cast<char>(value);
    file[at + 1] = static_cast<char>(value >> 8);
  };
  file[0] = '\xE9';
  file[2] = 2;
  put(0x0C, chip);
  put(0x0F, lowest);
  put(0x11, highest);
  file.replace(0x20, 4, "\x32\x54\xCD\xAB");
  file.replace(0xB0, 32, elf);
  return file;
}
