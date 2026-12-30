// Stands in for the Arduino core and for the part for the chip, so that the example can be
// compiled and run by the tests. It proves the interface, not that the example runs on a board.
#pragma once

#include "fake_board.h"
#include "otc/node.h"

constexpr int INPUT_PULLUP = 5;
constexpr int OUTPUT = 3;
constexpr int LOW = 0;

inline FakeBoard& arduinoBoard() {
  static FakeBoard board;
  return board;
}

struct OtcNode : otc::Node {
  OtcNode() : otc::Node(arduinoBoard()) {}
};

struct FakeSerial {
  void begin(unsigned long) {}
  void println(const char* text) { printf("%s\n", text); }
};
inline FakeSerial Serial;

inline void pinMode(uint8_t, uint8_t) {}
inline int digitalRead(uint8_t pin) { return arduinoBoard().readLevel(pin); }
inline uint32_t analogReadMilliVolts(uint8_t pin) { return static_cast<uint32_t>(arduinoBoard().measured[pin]); }
inline void configTime(long, int, const char*) {}
