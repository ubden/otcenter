#include "image.h"

#include <cstring>

namespace otc {

namespace {

constexpr uint8_t kMagic = 0xE9;
constexpr size_t kChip = 0x0C;
constexpr size_t kLowest = 0x0F;
constexpr size_t kHighest = 0x11;
constexpr size_t kDescription = 0x20;
constexpr uint8_t kDescriptionMagic[] = {0x32, 0x54, 0xCD, 0xAB};

struct Chip {
  std::string_view name;
  int number;
};

constexpr Chip kChips[] = {
    {"esp32", 0x00},   {"esp32s2", 0x02}, {"esp32c3", 0x05},  {"esp32s3", 0x09},
    {"esp32c2", 0x0C}, {"esp32c6", 0x0D}, {"esp32h2", 0x10},  {"esp32p4", 0x12},
    {"esp32c61", 0x14}, {"esp32c5", 0x17}, {"esp32s31", 0x20},
};

}  // namespace

int ImageHead::chipNumber(std::string_view chip) {
  for (const Chip& known : kChips) {
    if (known.name == chip) return known.number;
  }
  return -1;
}

void ImageHead::begin(std::string_view chip, int32_t revision) {
  isSmall_ = chip == "esp8266";
  chip_ = chipNumber(chip);
  revision_ = revision;
  size_ = 0;
  memset(bytes_, 0, kSize);
}

void ImageHead::add(const uint8_t* bytes, size_t size) {
  const size_t here = size < kSize - size_ ? size : kSize - size_;
  if (here > 0) memcpy(bytes_ + size_, bytes, here);
  size_ += here;
}

ImageHead::Verdict ImageHead::verdict() const {
  if (size_ == 0) return Verdict::Unknown;
  if (bytes_[0] != kMagic) return Verdict::OtherChip;
  if (size_ < kSize) return Verdict::Unknown;
  if (isSmall_) return Verdict::Fits;
  if (memcmp(bytes_ + kDescription, kDescriptionMagic, sizeof kDescriptionMagic) != 0 ||
      chip_ < 0 || number(kChip) != static_cast<uint32_t>(chip_)) {
    return Verdict::OtherChip;
  }
  if (revision_ < 0) return Verdict::Fits;
  const uint32_t revision = static_cast<uint32_t>(revision_);
  // Files from before the field existed have 0 there.
  const uint32_t highest = number(kHighest) == 0 ? 0xFFFF : number(kHighest);
  return revision >= number(kLowest) && revision <= highest ? Verdict::Fits : Verdict::OtherRevision;
}

const uint8_t* ImageHead::elf() const { return bytes_ + kElf; }

}  // namespace otc
