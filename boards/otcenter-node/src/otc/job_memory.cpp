#include "job_memory.h"

#include <cstring>

#include "text.h"

namespace otc {

namespace {

constexpr uint32_t kMagic = 0x3143544F;  // "OTC1"

void put(uint8_t*& at, uint64_t value, int size) {
  for (int i = 0; i < size; ++i) *at++ = static_cast<uint8_t>(value >> (8 * i));
}

uint64_t take(const uint8_t*& at, int size) {
  uint64_t value = 0;
  for (int i = 0; i < size; ++i) value |= static_cast<uint64_t>(*at++) << (8 * i);
  return value;
}

}  // namespace

bool Memory::load() {
  bool isFound = false;
  int damaged = 0;
  isUsable_ = false;
  for (uint8_t which = 0; which < 2; ++which) {
    uint8_t bytes[kSize];
    const Stored stored = board_.readRecord(which, bytes, kSize);
    if (stored == Stored::Failed) return false;
    const uint8_t* at = bytes;
    // Something that another program has left there is as good as nothing.
    if (stored == Stored::Nothing || take(at, 4) != kMagic) continue;
    const uint8_t* sum = bytes + kSize - 4;
    if (take(sum, 4) != crc32(bytes, kSize - 4)) {
      ++damaged;
      continue;
    }
    const uint32_t count = static_cast<uint32_t>(take(at, 4));
    if (isFound && static_cast<int32_t>(count - count_) < 0) continue;
    isFound = true;
    count_ = count;
    next_ = which ^ 1;
    content.lastJob = take(at, 8);
    const uint8_t flags = static_cast<uint8_t>(take(at, 1));
    content.isLoadOpen = flags & 1;
    content.hasReturned = flags & 2;
    content.hasFileMode = flags & 4;
    content.hasBeforeMode = flags & 8;
    content.fileMode = static_cast<uint8_t>(take(at, 1));
    content.beforeMode = static_cast<uint8_t>(take(at, 1));
    take(at, 1);
    memcpy(content.loaded, at, kHashSize);
    memcpy(content.before, at + kHashSize, kHashSize);
  }
  // One damaged copy and no other is the very first writing, cut off: no job was accepted yet.
  isUsable_ = isFound || damaged < 2;
  return isUsable_;
}

bool Memory::save() {
  if (!isUsable_) return false;
  uint8_t bytes[kSize];
  uint8_t* at = bytes;
  const int flags =
      (content.isLoadOpen ? 1 : 0) | (content.hasReturned ? 2 : 0) |
      (content.hasFileMode ? 4 : 0) | (content.hasBeforeMode ? 8 : 0);
  put(at, kMagic, 4);
  put(at, count_ + 1, 4);
  put(at, content.lastJob, 8);
  put(at, static_cast<uint64_t>(flags), 1);
  put(at, content.fileMode, 1);
  put(at, content.beforeMode, 1);
  put(at, 0, 1);
  memcpy(at, content.loaded, kHashSize);
  memcpy(at + kHashSize, content.before, kHashSize);
  at += 2 * kHashSize;
  put(at, crc32(bytes, kSize - 4), 4);
  uint8_t check[kSize];
  if (!board_.writeRecord(next_, bytes, kSize) ||
      board_.readRecord(next_, check, kSize) != Stored::Found || memcmp(bytes, check, kSize) != 0) {
    return false;
  }
  ++count_;
  next_ ^= 1;
  return true;
}

}  // namespace otc
