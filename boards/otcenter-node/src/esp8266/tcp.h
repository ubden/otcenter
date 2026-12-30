// One TCP connection on the ESP8266, straight on lwIP: the clients of the core wait for the
// network, this one does not. lwIP and the program never run at the same time on this chip, so
// nothing here needs a lock.
#pragma once

#include <cstddef>
#include <cstdint>

#include <lwip/tcp.h>

#include "../chip/name_query.h"

namespace otc::chip {

// An object must live as long as the program, because of NameQuery.
class Tcp {
 public:
  enum class State : uint8_t { Closed, Opening, Open };

  void open(const char* host, uint16_t port);
  // Also begins the next step of opening. Stays Open until the last byte was read.
  State state();
  const char* host() const { return host_; }
  // Bytes that were read, 0 without any.
  size_t read(uint8_t* out, size_t capacity);
  // Bytes that were taken, 0 when the buffer is full.
  size_t write(const uint8_t* bytes, size_t size);
  void close();

 private:
  bool connect();
  void letGo();

  static err_t onConnected(void* self, tcp_pcb* pcb, err_t error);
  static err_t onReceived(void* self, tcp_pcb* pcb, pbuf* bytes, err_t error);
  static void onError(void* self, err_t error);

  NameQuery query_;
  char host_[128] = "";
  uint16_t port_ = 0;
  bool isAsked_ = false;
  bool isNaming_ = false;
  bool isConnected_ = false;
  tcp_pcb* pcb_ = nullptr;
  pbuf* received_ = nullptr;
  size_t taken_ = 0;  // Bytes of the first pbuf that were read already.
  bool isEnded_ = false;
};

}  // namespace otc::chip
