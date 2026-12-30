// BearSSL needs about 6 KB of stack, the program of an ESP8266 has 4 KB. The core brings a
// second stack for that; this runs any piece of work on it.
#pragma once

#include <Arduino.h>

namespace otc::chip {

// Memory that must stay free for Wi-Fi and TCP when this library has taken its own.
constexpr uint32_t kReserve = 6000;

// Whether the heap can give `size` bytes, of which `largest` in one piece, and keep the reserve.
bool hasMemory(size_t size, size_t largest);
// Whether the heap that is chosen at present has one free piece of `size` bytes.
bool hasBlock(size_t size);

// The core ends the program when the second stack does not fit into the memory. So take() looks
// first, and says false. Each successful take() needs one give().
bool takeCryptoStack();
void giveCryptoStack();

// Runs `work` on the second stack. It must not call yield(), delay() or lwIP, and not itself.
void runOnCryptoStack(void (*work)(void*), void* argument);

template <typename Work>
void onCryptoStack(Work& work) {
  runOnCryptoStack([](void* argument) { (*static_cast<Work*>(argument))(); }, &work);
}

}  // namespace otc::chip
