// The other end of a connection of the chip part: one server that either holds a prepared
// answer or is the MQTT broker of fake_board.h.
#pragma once

#include <cstdint>
#include <string>

#include "../fake_board.h"

struct FakeServer {
  uint32_t address = 0x0501000A;  // 10.0.1.5 in network byte order.
  bool isNameKnown = true;
  bool isListening = true;
  std::string certificate = "certificate of the server";
  // What it sends when `broker` is null, and what it has got.
  std::string answer;
  std::string received;
  FakeBroker* broker = nullptr;
  // The server ends the connection when everything was read.
  bool endsThen = false;
  int connections = 0;
  std::string nameInTls = "-";

  void connect() {
    ++connections;
    received.clear();
    if (broker) broker->connect();
  }
  void take(const uint8_t* bytes, size_t size) {
    received.append(reinterpret_cast<const char*>(bytes), size);
    if (broker) broker->take(bytes, size);
  }
  size_t give(uint8_t* out, size_t capacity) {
    size_t size = 0;
    if (broker) {
      while (size < capacity && !broker->toBoard.empty()) {
        out[size++] = broker->toBoard.front();
        broker->toBoard.pop_front();
      }
      return size;
    }
    size = answer.size() < capacity ? answer.size() : capacity;
    memcpy(out, answer.data(), size);
    answer.erase(0, size);
    return size;
  }
  bool isEmpty() const { return broker ? broker->toBoard.empty() : answer.empty(); }
};
