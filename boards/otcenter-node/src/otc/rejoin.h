// When the Wi-Fi station has to be told to connect again. The cores do that by themselves after
// most losses, but not after all of them, for example not after a refused password.
#pragma once

#include <cstdint>

namespace otc {

class Rejoin {
 public:
  static constexpr uint32_t kPause = 30000;

  // The program has just told the station to connect.
  void start(uint32_t now) {
    isWanted_ = true;
    since_ = now;
  }
  // Ask all the time. True when the station has to connect again now.
  bool isDue(uint32_t now, bool hasAddress) {
    if (!isWanted_) return false;
    if (hasAddress) {
      since_ = now;
      return false;
    }
    if (now - since_ < kPause) return false;
    since_ = now;
    return true;
  }

 private:
  bool isWanted_ = false;
  uint32_t since_ = 0;
};

}  // namespace otc
