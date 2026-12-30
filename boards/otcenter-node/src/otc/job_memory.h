// The few bytes that the board must not forget: which jobs are used up and what the last load
// has replaced.
#pragma once

#include <cstdint>

#include "board.h"
#include "sizes.h"

namespace otc {

// Two copies with a checksum are written in turn, so a power cut can only destroy the newer one.
class Memory {
 public:
  explicit Memory(Board& board) : board_(board) {}

  struct Content {
    // `n` of the last job that was accepted.
    uint64_t lastJob = 0;
    // The restart into `loaded` was ordered, and it is not known yet how that ended.
    bool isLoadOpen = false;
    // The last load ended with the return to `before`.
    bool hasReturned = false;
    // The third byte of the loaded file. The ESP8266 core changes it while writing.
    bool hasFileMode = false;
    uint8_t fileMode = 0;
    // The same byte of `before`, when that program was loaded this way too.
    bool hasBeforeMode = false;
    uint8_t beforeMode = 0;
    uint8_t loaded[kHashSize] = {};
    uint8_t before[kHashSize] = {};
  };
  Content content;

  // False when the flash cannot be read, or when both copies were damaged. Then nobody knows
  // which jobs are used up, and no job may be accepted.
  bool load();
  bool isUsable() const { return isUsable_; }
  // False when nothing was written.
  bool save();

  // Magic, count, the content and a checksum.
  static constexpr size_t kSize = 4 + 4 + 8 + 4 + 2 * kHashSize + 4;

 private:
  Board& board_;
  bool isUsable_ = false;
  uint32_t count_ = 0;
  uint8_t next_ = 0;
};

}  // namespace otc
