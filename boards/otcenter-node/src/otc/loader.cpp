#include "loader.h"

#include <cstring>

#include "json_reader.h"
#include "text.h"

namespace otc {

namespace {

constexpr uint64_t kStandstill = 60000;
constexpr uint64_t kReportAfter = 1000;
constexpr uint64_t kRemindAfter = 10000;
constexpr uint32_t kReadTime = 20;
// While nothing comes of them, checks of signatures take at most this part of the time.
constexpr uint32_t kCheckShare = 10;

std::string_view word(Answer answer) {
  switch (answer) {
    case Answer::Accepted:
      return "accepted";
    case Answer::Fetching:
      return "fetching";
    case Answer::Ready:
      return "ready";
    case Answer::Refused:
      return "refused";
    case Answer::Failed:
      break;
  }
  return "failed";
}

std::string_view word(Why why) {
  switch (why) {
    case Why::Signature:
      return "signature";
    case Why::Device:
      return "device";
    case Why::Chip:
      return "chip";
    case Why::Version:
      return "version";
    case Why::Expired:
      return "expired";
    case Why::Replayed:
      return "replayed";
    case Why::Size:
      return "size";
    case Why::Space:
      return "space";
    case Why::Hash:
      return "hash";
    case Why::Download:
      return "download";
    case Why::Busy:
      return "busy";
    case Why::Load:
      return "load";
    case Why::Storage:
      return "storage";
    case Why::None:
      break;
  }
  return "";
}

}  // namespace

Reply Reply::of(std::string_view id, Answer answer, Why why) {
  Reply reply;
  copyText(reply.id, sizeof reply.id, id);
  reply.answer = answer;
  reply.why = why;
  return reply;
}

void Reply::write(JsonWriter& json) const {
  json.beginObject();
  json.number("v", 1);
  json.text("id", id);
  json.text("state", word(answer));
  if (why != Why::None) json.text("why", word(why));
  if (answer == Answer::Fetching) {
    json.number("done", done);
    json.number("size", size);
  }
  json.endObject();
}

void Loader::begin(const char* name, const Facts& facts, const Trust& trust) {
  name_ = name;
  facts_ = &facts;
  trust_ = trust;
}

// The time of the job is over. Without a clock nobody can say that it is not.
bool Loader::isOver(uint64_t now) const {
  int64_t utc = 0;
  if (!board_.utc(utc) || utc < 0) return true;
  return static_cast<uint64_t>(utc) >= until_ || now >= deadline_;
}

void Loader::addToHash(std::string_view text) {
  board_.addToHash(reinterpret_cast<const uint8_t*>(text.data()), text.size());
}

// Whether the signature is right for everything since beginHash().
bool Loader::isHashSigned(std::string_view signature) {
  uint8_t hash[kHashSize];
  board_.endHash(hash);
  uint8_t der[72];
  uint8_t plain[kSignatureSize];
  const size_t derSize = readBase64(signature, der, sizeof der);
  return trust_.isKnown && readDerSignature(der, derSize, plain) &&
         board_.isSigned(trust_.key, hash, plain);
}

// A signature can cost a second, and a message without a right one costs its sender nothing. A
// flood of them must not take the time from the machine.
void Loader::rest(uint32_t start, uint64_t now) {
  const uint32_t cost = board_.milliseconds() - start;
  restUntil_ = now + cost + uint64_t{cost} * kCheckShare;
}

// The signature of cmd/restart and cmd/confirm. Both sides build the text themselves. The last
// job in it makes a recorded word worthless for every other load. Only without a download: the
// file has the one hash of the board.
Why Loader::checkWord(std::string_view word, std::string_view elf, std::string_view signature,
                      uint64_t now) {
  if (!memory_.isUsable()) return Why::Storage;
  if (now < restUntil_) return Why::Busy;
  const uint32_t start = board_.milliseconds();
  char mac[sizeof facts_->mac];
  size_t size = 0;
  for (; facts_->mac[size]; ++size) {
    const char c = facts_->mac[size];
    mac[size] = c >= 'A' && c <= 'Z' ? static_cast<char>(c - 'A' + 'a') : c;
  }
  char number[21];
  size_t at = sizeof number;
  uint64_t left = memory_.content.lastJob;
  do {
    number[--at] = static_cast<char>('0' + left % 10);
    left /= 10;
  } while (left > 0);

  board_.beginHash();
  addToHash("otc1 ");
  addToHash(word);
  addToHash(" ");
  addToHash(name_);
  addToHash(" ");
  addToHash(std::string_view(mac, size));
  addToHash(" ");
  addToHash(std::string_view(number + at, sizeof number - at));
  if (!elf.empty()) {
    addToHash(" ");
    addToHash(elf);
  }
  const bool isRight = isHashSigned(signature);
  // Also after a right one: a recorded confirmation stays right until the next load.
  rest(start, now);
  return isRight ? Why::None : Why::Signature;
}

// Every field of the contract exactly once.
bool Loader::read(char* text, size_t size, Job& job) {
  enum : unsigned {
    kDevice = 1, kMac = 2, kChip = 4, kProject = 8, kVersion = 16, kElf = 32,
    kFileSize = 64, kSha256 = 128, kUrl = 256, kUntil = 512, kNumber = 1024, kAll = 2047,
  };
  JsonReader json(text, size);
  unsigned seen = 0;
  bool isRight = true;
  const auto once = [&](unsigned field) {
    if (seen & field) isRight = false;
    seen |= field;
  };
  std::string_view name;
  std::string_view value;
  while (isRight && json.nextField(name)) {
    if (name == "device") {
      once(kDevice);
      json.readText(job.device);
    } else if (name == "mac") {
      once(kMac);
      json.readText(job.mac);
    } else if (name == "chip") {
      once(kChip);
      json.readText(job.chip);
    } else if (name == "project") {
      once(kProject);
      json.readText(value);
    } else if (name == "version") {
      once(kVersion);
      json.readText(value);
    } else if (name == "elf") {
      once(kElf);
      uint8_t elf[kHashSize];
      if (json.readText(value) && !readHash(value, elf)) isRight = false;
    } else if (name == "size") {
      once(kFileSize);
      json.readNumber(job.size);
    } else if (name == "sha256") {
      once(kSha256);
      if (json.readText(value) && !readHash(value, job.sha256)) isRight = false;
    } else if (name == "url") {
      once(kUrl);
      json.readText(job.url);
    } else if (name == "until") {
      once(kUntil);
      json.readNumber(job.until);
    } else if (name == "n") {
      once(kNumber);
      json.readNumber(job.number);
    } else {
      json.skipValue();
    }
  }
  return isRight && json.isComplete() && seen == kAll;
}

// In the order of the contract, behind the signature.
Why Loader::check(const Job& job) const {
  if (job.device != name_ || job.mac != facts_->mac) return Why::Device;
  if (job.chip != facts_->chip) return Why::Chip;
  int64_t utc = 0;
  if (!board_.utc(utc) || utc < 0 || static_cast<uint64_t>(utc) >= job.until) return Why::Expired;
  if (job.number <= memory_.content.lastJob) return Why::Replayed;
  if (job.size == 0) return Why::Size;
  if (job.size > board_.programRoom()) return Why::Space;
  return Why::None;
}

Reply Loader::take(std::string_view id, char* job, size_t jobSize, std::string_view signature,
                   bool isOnTrial, uint64_t now) {
  const auto refuse = [&](Why why) { return Reply::of(id, Answer::Refused, why); };
  const bool isReady = stage_ == Stage::Ready && !isOver(now);
  if ((isFetching() || isReady) && id == id_) return said_;
  if (isFetching() || isOnTrial) return refuse(Why::Busy);
  // Without its memory the board could not keep an old job from coming again.
  if (!memory_.isUsable()) return refuse(Why::Storage);
  if (now < restUntil_) return refuse(Why::Busy);

  Job wanted = {};
  const uint32_t start = board_.milliseconds();
  Why why = Why::None;
  board_.beginHash();
  addToHash(std::string_view(job, jobSize));
  if (!isHashSigned(signature) || !read(job, jobSize, wanted)) {
    why = Why::Signature;
  } else {
    why = check(wanted);
  }
  const uint64_t before = memory_.content.lastJob;
  if (why == Why::None) {
    memory_.content.lastJob = wanted.number;
    if (!memory_.save()) {
      memory_.content.lastJob = before;
      why = Why::Storage;
    }
  }
  if (why != Why::None) {
    rest(start, now);
    return refuse(why);
  }
  copyText(id_, sizeof id_, id);
  // An address that is too long cannot be used; the download will say so.
  copyText(url_, sizeof url_, wanted.url.size() <= kMaxUrl ? wanted.url : std::string_view());
  memcpy(sha256_, wanted.sha256, kHashSize);
  size_ = static_cast<uint32_t>(wanted.size);
  until_ = wanted.until;
  int64_t utc = 0;
  board_.utc(utc);
  const uint64_t left = wanted.until - static_cast<uint64_t>(utc);
  deadline_ = now + left * 1000;
  received_ = 0;
  hasSaidProgress_ = false;
  stage_ = Stage::Accepted;
  said_ = Reply::of(id, Answer::Accepted);
  return said_;
}

void Loader::startDownload(uint64_t now) {
  stage_ = Stage::Fetching;
  movedAt_ = now;
  isStoring_ = true;
  head_.begin(facts_->chip, facts_->revision);
  const std::string_view url(url_);
  bool isUsable = url.substr(0, 8) == "https://" && url.size() > 8;
  for (char c : url) isUsable = isUsable && c > ' ' && c < 0x7F;
  board_.beginHash();
  if (!isUsable) {
    finish(Why::Download);
  } else if (!board_.beginProgram(size_)) {
    finish(Why::Storage);
  } else if (!board_.openDownload(url_, trust_.certificate)) {
    finish(Why::Download);
  }
}

void Loader::finish(Why why) {
  board_.closeDownload();
  if (why == Why::None) {
    stage_ = Stage::Ready;
    said_ = Reply::of(id_, Answer::Ready);
  } else {
    board_.dropProgram();
    stage_ = Stage::Failed;
    failure_ = why;
  }
  hasSaidProgress_ = false;
}

// A file for another chip is still read to its end: only its hash tells whether it is really
// for another chip or was damaged on the way. But it is not written.
bool Loader::store(const uint8_t* bytes, size_t size) {
  head_.add(bytes, size);
  if (!isStoring_) return true;
  const ImageHead::Verdict verdict = head_.verdict();
  if (verdict == ImageHead::Verdict::OtherChip || verdict == ImageHead::Verdict::OtherRevision) {
    isStoring_ = false;
    board_.dropProgram();
    return true;
  }
  return board_.writeProgram(bytes, size);
}

Why Loader::examine() {
  if (received_ != size_) return Why::Size;
  uint8_t hash[kHashSize];
  board_.endHash(hash);
  if (memcmp(hash, sha256_, kHashSize) != 0) return Why::Hash;
  switch (head_.verdict()) {
    case ImageHead::Verdict::Fits:
      break;
    case ImageHead::Verdict::OtherRevision:
      return Why::Version;
    default:
      return Why::Chip;
  }
  // The bytes were right when they came, so what is wrong now is the flash.
  return board_.endProgram() ? Why::None : Why::Storage;
}

bool Loader::readOnce(uint64_t now) {
  size_t size = 0;
  switch (board_.readDownload(piece_, sizeof piece_, size)) {
    case Fetch::Waiting:
      if (now - movedAt_ >= kStandstill) finish(Why::Download);
      return false;
    case Fetch::Data:
      break;
    case Fetch::End:
      finish(examine());
      return false;
    case Fetch::Failed:
      finish(Why::Download);
      return false;
  }
  if (size > size_ - received_) {
    finish(Why::Size);
    return false;
  }
  movedAt_ = now;
  received_ += static_cast<uint32_t>(size);
  board_.addToHash(piece_, size);
  if (!store(piece_, size)) finish(Why::Storage);
  return stage_ == Stage::Fetching;
}

void Loader::poll(uint64_t now) {
  if (stage_ == Stage::Accepted) {
    startDownload(now);
    return;
  }
  if (stage_ != Stage::Fetching) return;
  // A server that gives a few bytes a minute must not hold the loader for days, and behind this
  // moment the program could not be started anyway.
  if (now >= deadline_) {
    finish(Why::Download);
    return;
  }
  const uint32_t start = board_.milliseconds();
  while (readOnce(now) && board_.milliseconds() - start < kReadTime) {
  }
}

bool Loader::news(Reply& reply, uint64_t now) {
  if (stage_ == Stage::Failed) {
    reply = Reply::of(id_, Answer::Failed, failure_);
    stage_ = Stage::Idle;
    return true;
  }
  if (stage_ == Stage::Ready) {
    if (hasSaidProgress_) return false;
    hasSaidProgress_ = true;
    reply = said_;
    return true;
  }
  if (stage_ != Stage::Fetching) return false;
  const uint64_t quiet = now - saidAt_;
  const bool isDue = !hasSaidProgress_ || quiet >= kRemindAfter ||
                     (quiet >= kReportAfter && received_ > said_.done);
  if (!isDue) return false;
  hasSaidProgress_ = true;
  saidAt_ = now;
  said_ = Reply::of(id_, Answer::Fetching);
  said_.done = received_;
  said_.size = size_;
  reply = said_;
  return true;
}

Why Loader::release(std::string_view load, std::string_view signature, uint64_t now) {
  if (stage_ != Stage::Ready || load != id_) return Why::Load;
  // Before anything changes, even when it is only a program that is too old.
  const Why why = checkWord("restart", {}, signature, now);
  if (why != Why::None) return why;
  if (!isOver(now)) return Why::None;
  board_.dropProgram();
  stage_ = Stage::Idle;
  return Why::Expired;
}

Why Loader::mayConfirm(std::string_view elf, std::string_view signature, uint64_t now) {
  if (isFetching()) return Why::Busy;
  return checkWord("confirm", elf, signature, now);
}

void Loader::noteStart() {
  Memory::Content& content = memory_.content;
  content.isLoadOpen = true;
  content.hasReturned = false;
  const bool isSmall = std::string_view(facts_->chip) == "esp8266";
  content.hasBeforeMode = content.hasFileMode;
  content.beforeMode = content.fileMode;
  content.hasFileMode = isSmall;
  content.fileMode = head_.fileMode();
  memcpy(content.loaded, isSmall ? sha256_ : head_.elf(), kHashSize);
  memcpy(content.before, facts_->elf, kHashSize);
  // If this cannot be written, the board still returns, but will not say so.
  memory_.save();
}

}  // namespace otc
