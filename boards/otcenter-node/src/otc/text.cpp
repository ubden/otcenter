#include "text.h"

#include <cstring>

namespace otc {

namespace {

int hexDigit(char c) {
  if (c >= '0' && c <= '9') return c - '0';
  if (c >= 'a' && c <= 'f') return c - 'a' + 10;
  if (c >= 'A' && c <= 'F') return c - 'A' + 10;
  return -1;
}

int base64Digit(char c) {
  if (c >= 'A' && c <= 'Z') return c - 'A';
  if (c >= 'a' && c <= 'z') return c - 'a' + 26;
  if (c >= '0' && c <= '9') return c - '0' + 52;
  if (c == '+') return 62;
  if (c == '/') return 63;
  return -1;
}

// One INTEGER of a signature: positive, in the shortest form, at most 32 bytes.
bool readDerNumber(const uint8_t*& at, const uint8_t* end, uint8_t out[32]) {
  if (end - at < 2 || at[0] != 0x02) return false;
  size_t size = at[1];
  at += 2;
  if (size == 0 || size > 33 || static_cast<size_t>(end - at) < size) return false;
  const uint8_t* number = at;
  at += size;
  if (number[0] & 0x80) return false;
  if (number[0] == 0 && size > 1) {
    if (!(number[1] & 0x80)) return false;
    ++number;
    --size;
  }
  if (size > 32) return false;
  memset(out, 0, 32);
  memcpy(out + 32 - size, number, size);
  return true;
}

}  // namespace

bool isNodeName(std::string_view text) {
  if (text.empty() || text.size() > 32) return false;
  for (char c : text) {
    if (!((c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c == '-')) return false;
  }
  return true;
}

bool isId(std::string_view text) {
  if (text.empty() || text.size() > 32) return false;
  for (char c : text) {
    if (hexDigit(c) < 0) return false;
  }
  return true;
}

bool readHex(std::string_view text, uint8_t* out, size_t size) {
  if (text.size() != 2 * size) return false;
  for (size_t i = 0; i < size; ++i) {
    const int high = hexDigit(text[2 * i]);
    const int low = hexDigit(text[2 * i + 1]);
    if (high < 0 || low < 0) return false;
    out[i] = static_cast<uint8_t>(high << 4 | low);
  }
  return true;
}

bool readHash(std::string_view text, uint8_t out[32]) {
  for (char c : text) {
    if (c >= 'A' && c <= 'F') return false;
  }
  return readHex(text, out, 32);
}

void writeHex(const uint8_t* bytes, size_t size, char* out) {
  constexpr char kDigits[] = "0123456789abcdef";
  for (size_t i = 0; i < size; ++i) {
    out[2 * i] = kDigits[bytes[i] >> 4];
    out[2 * i + 1] = kDigits[bytes[i] & 15];
  }
}

size_t readBase64(std::string_view text, uint8_t* out, size_t capacity) {
  if (text.empty() || text.size() % 4 != 0) return 0;
  size_t padding = 0;
  while (padding < 2 && text[text.size() - 1 - padding] == '=') ++padding;
  const size_t size = text.size() / 4 * 3 - padding;
  if (size > capacity) return 0;
  uint32_t bits = 0;
  size_t written = 0;
  for (size_t i = 0; i < text.size(); ++i) {
    const bool isPadding = i >= text.size() - padding;
    const int digit = isPadding ? 0 : base64Digit(text[i]);
    if (digit < 0) return 0;
    bits = bits << 6 | static_cast<uint32_t>(digit);
    if (i % 4 != 3) continue;
    for (int shift = 16; shift >= 0; shift -= 8) {
      const uint8_t byte = static_cast<uint8_t>(bits >> shift);
      if (written < size) {
        out[written++] = byte;
      } else if (byte != 0) {
        return 0;  // Bits that belong to no byte must be zero.
      }
    }
    bits = 0;
  }
  return written;
}

bool readDerSignature(const uint8_t* der, size_t size, uint8_t out[64]) {
  if (size < 8 || size > 72 || der[0] != 0x30 || der[1] != size - 2) return false;
  const uint8_t* at = der + 2;
  const uint8_t* end = der + size;
  return readDerNumber(at, end, out) && readDerNumber(at, end, out + 32) && at == end;
}

size_t utf8Size(const uint8_t* text, size_t size) {
  if (size == 0) return 0;
  const uint8_t first = text[0];
  if (first < 0x80) return 1;
  size_t length = 0;
  uint8_t low = 0x80;
  uint8_t high = 0xBF;
  if (first >= 0xC2 && first <= 0xDF) {
    length = 2;
  } else if (first >= 0xE0 && first <= 0xEF) {
    length = 3;
    if (first == 0xE0) low = 0xA0;
    if (first == 0xED) high = 0x9F;
  } else if (first >= 0xF0 && first <= 0xF4) {
    length = 4;
    if (first == 0xF0) low = 0x90;
    if (first == 0xF4) high = 0x8F;
  } else {
    return 0;
  }
  if (size < length || text[1] < low || text[1] > high) return 0;
  for (size_t i = 2; i < length; ++i) {
    if ((text[i] & 0xC0) != 0x80) return 0;
  }
  return length;
}

void copyText(char* out, size_t capacity, std::string_view text) {
  const size_t size = text.size() < capacity ? text.size() : capacity - 1;
  memcpy(out, text.data(), size);
  out[size] = 0;
}

uint32_t crc32(const uint8_t* bytes, size_t size) {
  uint32_t crc = 0xFFFFFFFFu;
  for (size_t i = 0; i < size; ++i) {
    crc ^= bytes[i];
    for (int bit = 0; bit < 8; ++bit) crc = crc >> 1 ^ (crc & 1 ? 0xEDB88320u : 0u);
  }
  return ~crc;
}

}  // namespace otc
