#include "json_reader.h"

#include "text.h"

namespace otc {

namespace {

bool isDigit(char c) { return c >= '0' && c <= '9'; }

}  // namespace

bool JsonReader::fail() {
  place_ = Place::Failed;
  return false;
}

void JsonReader::skipSpace() {
  while (at_ < size_) {
    const char c = text_[at_];
    if (c != ' ' && c != '\t' && c != '\n' && c != '\r') return;
    ++at_;
  }
}

bool JsonReader::take(char expected) {
  if (peek() != expected) return fail();
  ++at_;
  return true;
}

bool JsonReader::takeWord(std::string_view word) {
  if (std::string_view(text_ + at_, size_ - at_).substr(0, word.size()) != word) return fail();
  at_ += word.size();
  return true;
}

// Four hexadecimal digits.
bool JsonReader::takeUnit(uint32_t& unit) {
  uint8_t bytes[2];
  if (size_ - at_ < 4 || !readHex(std::string_view(text_ + at_, 4), bytes, 2)) return fail();
  unit = static_cast<uint32_t>(bytes[0]) << 8 | bytes[1];
  at_ += 4;
  return true;
}

// What an escape stands for is never longer than the escape itself.
bool JsonReader::takeEscape(size_t& out) {
  const char kind = peek();
  ++at_;
  switch (kind) {
    case '"':
    case '\\':
    case '/':
      text_[out++] = kind;
      return true;
    case 'b':
      text_[out++] = '\b';
      return true;
    case 'f':
      text_[out++] = '\f';
      return true;
    case 'n':
      text_[out++] = '\n';
      return true;
    case 'r':
      text_[out++] = '\r';
      return true;
    case 't':
      text_[out++] = '\t';
      return true;
    case 'u':
      break;
    default:
      return fail();
  }
  uint32_t code = 0;
  if (!takeUnit(code)) return false;
  if (code >= 0xDC00 && code <= 0xDFFF) return fail();
  if (code >= 0xD800 && code <= 0xDBFF) {
    uint32_t low = 0;
    if (!take('\\') || !take('u') || !takeUnit(low)) return false;
    if (low < 0xDC00 || low > 0xDFFF) return fail();
    code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
  }
  const auto put = [&](uint32_t byte) { text_[out++] = static_cast<char>(byte); };
  if (code < 0x80) {
    put(code);
  } else if (code < 0x800) {
    put(0xC0 | code >> 6);
    put(0x80 | (code & 0x3F));
  } else if (code < 0x10000) {
    put(0xE0 | code >> 12);
    put(0x80 | (code >> 6 & 0x3F));
    put(0x80 | (code & 0x3F));
  } else {
    put(0xF0 | code >> 18);
    put(0x80 | (code >> 12 & 0x3F));
    put(0x80 | (code >> 6 & 0x3F));
    put(0x80 | (code & 0x3F));
  }
  return true;
}

bool JsonReader::takeText(std::string_view& value) {
  if (!take('"')) return false;
  const size_t start = at_;
  size_t out = at_;
  while (at_ < size_) {
    const char c = text_[at_];
    if (c == '"') {
      ++at_;
      value = std::string_view(text_ + start, out - start);
      return true;
    }
    if (c == '\\') {
      ++at_;
      if (at_ >= size_) return fail();
      if (!takeEscape(out)) return false;
      continue;
    }
    const auto* bytes = reinterpret_cast<const uint8_t*>(text_ + at_);
    const size_t length = utf8Size(bytes, size_ - at_);
    if (length == 0 || bytes[0] < 0x20) return fail();
    for (size_t i = 0; i < length; ++i) text_[out++] = text_[at_++];
  }
  return fail();
}

bool JsonReader::takeNumber(std::string_view& digits) {
  const size_t start = at_;
  if (peek() == '-') ++at_;
  if (peek() == '0') {
    ++at_;
  } else {
    if (!isDigit(peek())) return fail();
    while (isDigit(peek())) ++at_;
  }
  if (peek() == '.') {
    ++at_;
    if (!isDigit(peek())) return fail();
    while (isDigit(peek())) ++at_;
  }
  if (peek() == 'e' || peek() == 'E') {
    ++at_;
    if (peek() == '+' || peek() == '-') ++at_;
    if (!isDigit(peek())) return fail();
    while (isDigit(peek())) ++at_;
  }
  digits = std::string_view(text_ + start, at_ - start);
  return true;
}

bool JsonReader::takeName(std::string_view& name) {
  skipSpace();
  if (!takeText(name)) return false;
  skipSpace();
  return take(':');
}

bool JsonReader::nextField(std::string_view& name) {
  if (place_ == Place::Before) {
    skipSpace();
    if (!take('{')) return false;
    place_ = Place::Inside;
  }
  if (place_ != Place::Inside) return false;
  skipSpace();
  if (peek() == '}') {
    ++at_;
    place_ = Place::After;
    return false;
  }
  if (!isFirst_ && !take(',')) return false;
  isFirst_ = false;
  return takeName(name);
}

bool JsonReader::readText(std::string_view& value) {
  if (place_ != Place::Inside) return false;
  skipSpace();
  return takeText(value);
}

bool JsonReader::readNumber(uint64_t& value) {
  if (place_ != Place::Inside) return false;
  skipSpace();
  std::string_view digits;
  if (!takeNumber(digits)) return false;
  if (digits.size() > 16) return fail();
  uint64_t number = 0;
  for (char c : digits) {
    if (!isDigit(c)) return fail();
    number = number * 10 + static_cast<uint64_t>(c - '0');
  }
  if (number >= uint64_t{1} << 53) return fail();
  value = number;
  return true;
}

bool JsonReader::skipScalar() {
  std::string_view ignored;
  switch (peek()) {
    case '"':
      return takeText(ignored);
    case 't':
      return takeWord("true");
    case 'f':
      return takeWord("false");
    case 'n':
      return takeWord("null");
    default:
      return takeNumber(ignored);
  }
}

// Without recursion: the stack of a small chip is short.
bool JsonReader::skipValue() {
  if (place_ != Place::Inside) return false;
  std::string_view ignored;
  uint32_t areObjects = 0;  // One bit for each open bracket, the innermost lowest.
  unsigned depth = 0;
  for (;;) {
    skipSpace();
    const char c = peek();
    if (c == '{' || c == '[') {
      if (depth == kMaxDepth) return fail();
      ++at_;
      ++depth;
      areObjects = areObjects << 1 | (c == '{' ? 1u : 0u);
      skipSpace();
      if (peek() != (c == '{' ? '}' : ']')) {
        if (c == '{' && !takeName(ignored)) return false;
        continue;
      }
    } else if (!skipScalar()) {
      return false;
    }
    // A value has ended, or an empty bracket is about to.
    for (;;) {
      if (depth == 0) return true;
      skipSpace();
      const bool isObject = areObjects & 1;
      if (peek() == ',') {
        ++at_;
        if (isObject && !takeName(ignored)) return false;
        break;
      }
      if (!take(isObject ? '}' : ']')) return false;
      areObjects >>= 1;
      --depth;
    }
  }
}

bool JsonReader::isComplete() {
  if (place_ != Place::After) return false;
  skipSpace();
  return at_ == size_ || fail();
}

}  // namespace otc
