// The beginning of a program file, as far as it tells for which chip the file was made.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

#include "sizes.h"

namespace otc {

class ImageHead {
 public:
  enum class Verdict : uint8_t {
    Unknown,  // Not enough bytes yet.
    Fits,
    OtherChip,
    OtherRevision,
  };

  // `revision` is major * 100 + minor, or -1.
  void begin(std::string_view chip, int32_t revision);
  void add(const uint8_t* bytes, size_t size);
  Verdict verdict() const;
  // The third byte of the file: how the chip talks to its flash.
  uint8_t fileMode() const { return bytes_[2]; }
  // SHA-256 of the ELF file. Only for a file that fits and is not for an ESP8266.
  const uint8_t* elf() const;

  // The number in the files for this chip, or -1. The ESP8266 has none.
  static int chipNumber(std::string_view chip);

 private:
  static constexpr size_t kElf = 0xB0;
  static constexpr size_t kSize = kElf + kHashSize;

  uint32_t number(size_t at) const { return bytes_[at] | static_cast<uint32_t>(bytes_[at + 1]) << 8; }

  bool isSmall_ = false;
  int chip_ = -1;
  int32_t revision_ = -1;
  size_t size_ = 0;
  uint8_t bytes_[kSize] = {};
};

}  // namespace otc
