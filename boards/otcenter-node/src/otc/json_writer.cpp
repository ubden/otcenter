#include "json_writer.h"

#include <cmath>

#include "text.h"

namespace otc {

void JsonWriter::put(char c) {
  if (size_ < capacity_) out_[size_] = c;
  ++size_;
}

void JsonWriter::put(std::string_view text) {
  for (char c : text) put(c);
}

void JsonWriter::digits(uint64_t value) {
  char buffer[20];
  size_t count = 0;
  do {
    buffer[count++] = static_cast<char>('0' + value % 10);
    value /= 10;
  } while (value > 0);
  while (count > 0) put(buffer[--count]);
}

void JsonWriter::name(const char* name) {
  if (needsComma_) put(',');
  put('"');
  put(std::string_view(name));
  put('"');
  put(':');
  needsComma_ = true;
}

void JsonWriter::beginObject() {
  if (needsComma_) put(',');
  put('{');
  needsComma_ = false;
}

void JsonWriter::endObject() {
  put('}');
  needsComma_ = true;
}

void JsonWriter::beginArray(const char* key) {
  name(key);
  put('[');
  needsComma_ = false;
}

void JsonWriter::endArray() {
  put(']');
  needsComma_ = true;
}

void JsonWriter::text(const char* key, std::string_view value) {
  constexpr char kDigits[] = "0123456789abcdef";
  name(key);
  put('"');
  const auto* bytes = reinterpret_cast<const uint8_t*>(value.data());
  for (size_t at = 0; at < value.size();) {
    const size_t length = utf8Size(bytes + at, value.size() - at);
    if (length == 0) {
      // Not UTF-8, for example a sketch that was saved in an old Windows encoding.
      put('?');
      ++at;
      continue;
    }
    const uint8_t c = bytes[at];
    if (c == '"' || c == '\\') {
      put('\\');
      put(static_cast<char>(c));
    } else if (c < 0x20) {
      put("\\u00");
      put(kDigits[c >> 4]);
      put(kDigits[c & 15]);
    } else {
      put(value.substr(at, length));
    }
    at += length;
  }
  put('"');
}

void JsonWriter::number(const char* key, int64_t value) {
  name(key);
  if (value < 0) put('-');
  digits(value < 0 ? 0 - static_cast<uint64_t>(value) : static_cast<uint64_t>(value));
}

void JsonWriter::boolean(const char* key, bool value) {
  name(key);
  put(value ? std::string_view("true") : std::string_view("false"));
}

bool JsonWriter::isNumber(double value) { return std::isfinite(value) && std::fabs(value) < 9e12; }

void JsonWriter::decimal(const char* key, double value) {
  name(key);
  const int64_t thousandths = std::llround(value * 1000.0);
  if (thousandths < 0) put('-');
  const uint64_t size = static_cast<uint64_t>(thousandths < 0 ? -thousandths : thousandths);
  digits(size / 1000);
  uint32_t rest = static_cast<uint32_t>(size % 1000);
  if (rest == 0) return;
  put('.');
  for (uint32_t unit = 100; rest > 0; unit /= 10) {
    put(static_cast<char>('0' + rest / unit));
    rest %= unit;
  }
}

}  // namespace otc
