// Small helpers for names, hexadecimal digits, base64, UTF-8 and signatures in DER form.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

namespace otc {

// 1 to 32 lower case letters, digits or '-'.
bool isNodeName(std::string_view text);

// 1 to 32 hexadecimal digits.
bool isId(std::string_view text);

// Exactly `size` bytes as hexadecimal digits.
bool readHex(std::string_view text, uint8_t* out, size_t size);

// A SHA-256 as it stands in the messages: 64 digits, only in lower case.
bool readHash(std::string_view text, uint8_t out[32]);

// Writes 2 * size digits in lower case, without a zero at the end.
void writeHex(const uint8_t* bytes, size_t size, char* out);

// Strict base64 with padding. Returns the number of bytes, 0 when the text is wrong or too long.
size_t readBase64(std::string_view text, uint8_t* out, size_t capacity);

// Turns an ECDSA P-256 signature from DER into the 32 bytes of r and the 32 bytes of s.
bool readDerSignature(const uint8_t* der, size_t size, uint8_t out[64]);

// Length of the valid UTF-8 character at the start of `text`, 0 when there is none.
size_t utf8Size(const uint8_t* text, size_t size);

// Copies as much as fits, and always writes a zero at the end.
void copyText(char* out, size_t capacity, std::string_view text);

uint32_t crc32(const uint8_t* bytes, size_t size);

}  // namespace otc
