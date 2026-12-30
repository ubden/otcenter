// Asks lwIP for the IPv4 address of a name without waiting. Used by both families.
#pragma once

#include <atomic>
#include <cstddef>
#include <cstdint>

#include <lwip/dns.h>

namespace otc::chip {

// lwIP cannot take back a question and calls when it is answered. So an object must live as long
// as the program, and it asks only one question at a time.
class NameQuery {
 public:
  enum class State : uint8_t { Idle, Asking, Found, Failed };

  // False when an earlier question is still open; try again later. An address like "10.0.1.5"
  // is found at once.
  bool ask(const char* host);
  State state() const { return state_.load(); }
  // In network byte order. Only with State::Found.
  uint32_t address() const { return address_; }

 private:
  static int askNow(void* self);
  static void onAnswer(const char* name, const ip_addr_t* address, void* self);
  void finish(const ip_addr_t* address);

  const char* host_ = nullptr;
  uint32_t address_ = 0;
  // On an ESP32 the answer comes from another task: `address_` is written before `state_`.
  std::atomic<State> state_{State::Idle};
};

}  // namespace otc::chip
