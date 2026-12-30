// The macros of both cores that can hit a name in our code. From cores/esp32/Arduino.h and
// cores/esp8266/Arduino.h (addresses in the Arduino.h next door).
#pragma once

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#define PI 3.1415926535897932384626433832795
#define SERIAL 0x0
#define DISPLAY 0x1
#define DEFAULT 1
#define EXTERNAL 0
#define RISING 0x01
#define FALLING 0x02
#define CHANGE 0x03
#define LOW 0x0
#define HIGH 0x1
#define _min(a, b) ((a) < (b) ? (a) : (b))
#define _max(a, b) ((a) > (b) ? (a) : (b))
#define sq(x) ((x) * (x))
#define constrain(amt, low, high) ((amt) < (low) ? (low) : ((amt) > (high) ? (high) : (amt)))
#define lowByte(w) ((uint8_t)((w)&0xff))
#define highByte(w) ((uint8_t)((w) >> 8))
#define bitRead(value, bit) (((value) >> (bit)) & 0x01)
#define bit(b) (1UL << (b))
#define _BV(b) (1UL << (b))
#define word(...) makeWord(__VA_ARGS__)
#define F(text) (text)

uint32_t millis();
void delay(uint32_t milliseconds);
void pinMode(uint8_t pin, uint8_t mode);
void digitalWrite(uint8_t pin, uint8_t level);
int digitalRead(uint8_t pin);

struct FakeSerial {
  void begin(unsigned long) {}
  void println(const char* text) { printf("%s\n", text); }
  void println(int number) { printf("%d\n", number); }
  void print(const char* text) { printf("%s", text); }
};
extern FakeSerial Serial;
