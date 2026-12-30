#include "http.h"

#include <cstring>
#include <string_view>

#include "text.h"

namespace otc {

namespace {

constexpr size_t kLongestHead = 4096;

char lower(char c) { return c >= 'A' && c <= 'Z' ? static_cast<char>(c + 32) : c; }

// Whether `line` is the field `name` (in lower case); `value` gets what stands behind the colon.
bool isField(std::string_view line, std::string_view name, std::string_view& value) {
  if (line.size() <= name.size() || line[name.size()] != ':') return false;
  for (size_t i = 0; i < name.size(); ++i) {
    if (lower(line[i]) != name[i]) return false;
  }
  value = line.substr(name.size() + 1);
  const auto isBlank = [](char c) { return c == ' ' || c == '\t'; };
  while (!value.empty() && isBlank(value.front())) value.remove_prefix(1);
  while (!value.empty() && isBlank(value.back())) value.remove_suffix(1);
  return true;
}

bool readNumber(std::string_view text, uint32_t largest, uint32_t& number) {
  uint64_t value = 0;
  for (char c : text) {
    if (c < '0' || c > '9') return false;
    value = value * 10 + static_cast<uint64_t>(c - '0');
    if (value > largest) return false;
  }
  number = static_cast<uint32_t>(value);
  return !text.empty();
}

}  // namespace

bool HttpDownload::readUrl(const char* url, char (&host)[128], uint16_t& port) {
  constexpr std::string_view kScheme = "https://";
  std::string_view rest(url);
  if (rest.size() > kMaxUrl || rest.substr(0, kScheme.size()) != kScheme) return false;
  rest.remove_prefix(kScheme.size());
  const size_t slash = rest.find('/');
  const std::string_view place = rest.substr(0, slash);
  const std::string_view path = slash == std::string_view::npos ? "/" : rest.substr(slash);
  for (char c : path) {
    if (c <= ' ' || c >= 0x7F || c == '#') return false;
  }
  for (char c : place) {
    const bool isPlain = (c >= '0' && c <= '9') || (lower(c) >= 'a' && lower(c) <= 'z') ||
                         c == '.' || c == '-' || c == '_' || c == ':';
    if (!isPlain) return false;
  }
  const size_t colon = place.find(':');
  const std::string_view name = place.substr(0, colon);
  uint32_t number = 443;
  if (colon != std::string_view::npos && !readNumber(place.substr(colon + 1), 0xFFFF, number)) return false;
  if (name.empty() || name.size() >= sizeof host || number == 0) return false;
  copyText(host, sizeof host, name);
  port = static_cast<uint16_t>(number);

  requestSize_ = 0;
  const auto add = [this](std::string_view text) {
    // The longest address fits: kMaxUrl and 60 characters around it.
    memcpy(request_ + requestSize_, text.data(), text.size());
    requestSize_ += text.size();
  };
  add("GET ");
  add(path);
  add(" HTTP/1.1\r\nHost: ");
  add(place);
  add("\r\nConnection: close\r\n\r\n");
  return true;
}

bool HttpDownload::open(const char* url, const uint8_t certificate[kHashSize]) {
  close();
  char host[128];
  uint16_t port = 0;
  if (!readUrl(url, host, port)) return false;
  requestSent_ = 0;
  lineSize_ = 0;
  headSize_ = 0;
  hasLength_ = false;
  left_ = 0;
  stage_ = Stage::Opening;
  connection_.open(host, port, certificate);
  return true;
}

void HttpDownload::close() {
  connection_.close();
  stage_ = Stage::Closed;
}

Fetch HttpDownload::fail() {
  connection_.close();
  stage_ = Stage::Failed;
  return Fetch::Failed;
}

// One line of the head without its end. False ends the download.
bool HttpDownload::takeLine() {
  const bool isWhole = lineSize_ < sizeof line_;
  std::string_view line(line_, lineSize_);
  if (!line.empty() && line.back() == '\r') line.remove_suffix(1);
  lineSize_ = 0;
  if (stage_ == Stage::Status) {
    stage_ = Stage::Fields;
    return line.size() >= 12 && line.substr(0, 7) == "HTTP/1." && line.substr(8, 4) == " 200" &&
           (line.size() == 12 || line[12] == ' ');
  }
  if (line.empty()) {
    stage_ = Stage::Body;
    return hasLength_;
  }
  std::string_view value;
  if (isField(line, "transfer-encoding", value)) return false;
  if (!isField(line, "content-length", value)) return true;
  if (hasLength_ || !isWhole) return false;
  hasLength_ = true;
  return readNumber(value, 0xFFFFFFFFu, left_);
}

size_t HttpDownload::readHead(const uint8_t* bytes, size_t size) {
  size_t at = 0;
  while (at < size && stage_ != Stage::Body) {
    const char c = static_cast<char>(bytes[at++]);
    if (++headSize_ > kLongestHead) {
      stage_ = Stage::Failed;
      return at;
    }
    if (c != '\n') {
      if (lineSize_ < sizeof line_) line_[lineSize_++] = c;
    } else if (!takeLine()) {
      stage_ = Stage::Failed;
      return at;
    }
  }
  return at;
}

Fetch HttpDownload::read(uint8_t* out, size_t capacity, size_t& size) {
  if (stage_ == Stage::Closed || stage_ == Stage::Failed) return Fetch::Failed;
  if (stage_ == Stage::Opening) {
    const LinkState state = connection_.state();
    if (state == LinkState::Closed) return fail();
    if (state == LinkState::Opening) return Fetch::Waiting;
    stage_ = Stage::Asking;
  }
  if (stage_ == Stage::Asking) {
    const int sent = connection_.write(reinterpret_cast<const uint8_t*>(request_) + requestSent_,
                                       requestSize_ - requestSent_);
    if (sent < 0) return fail();
    requestSent_ += static_cast<size_t>(sent);
    if (requestSent_ < requestSize_) return Fetch::Waiting;
    stage_ = Stage::Status;
  }
  if (stage_ == Stage::Body && left_ == 0) return Fetch::End;

  const bool isBody = stage_ == Stage::Body;
  const size_t wanted = isBody && left_ < capacity ? left_ : capacity;
  const int got = connection_.read(out, wanted);
  // The end of the connection before the last byte is no end of the file.
  if (got < 0) return fail();
  if (got == 0) return Fetch::Waiting;
  size = static_cast<size_t>(got);
  if (!isBody) {
    const size_t head = readHead(out, size);
    if (stage_ == Stage::Failed) return fail();
    size -= head;
    if (stage_ != Stage::Body) return Fetch::Waiting;
    // What comes behind the announced end does not belong to the file.
    if (size > left_) size = left_;
    if (size == 0) return left_ == 0 ? Fetch::End : Fetch::Waiting;
    memmove(out, out + head, size);
  }
  left_ -= static_cast<uint32_t>(size);
  return Fetch::Data;
}

}  // namespace otc
