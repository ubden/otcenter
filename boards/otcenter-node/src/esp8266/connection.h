// TCP and TLS on the ESP8266: lwIP and BearSSL, neither of which waits for the network. Only
// the arithmetic of a TLS handshake takes its time: seconds, in a few long steps.
#pragma once

#include "../otc/connection.h"
#include "tcp.h"

namespace otc::chip {

struct TlsSession;

class Esp8266Connection final : public Connection {
 public:
  // The largest TLS record that the server may send. A larger one ends the connection.
  explicit Esp8266Connection(size_t largestRecord) : largestRecord_(largestRecord) {}

  void open(const char* host, uint16_t port, const uint8_t* certificate) override;
  LinkState state() override;
  int read(uint8_t* out, size_t capacity) override;
  int write(const uint8_t* bytes, size_t size) override;
  void close() override;

  // The last attempt failed because the memory was not enough.
  bool isShortOfMemory() const { return isShortOfMemory_; }
  // The last connection ended because the server has sent a record larger than `largestRecord`.
  bool isRecordTooLarge() const { return isRecordTooLarge_; }

 private:
  enum class Stage : uint8_t { Closed, Connecting, Greeting, Open };

  bool beginTls();
  void endTls();
  // Moves bytes between the network and BearSSL until nothing goes on. False when it is over.
  bool pump();

  const size_t largestRecord_;
  Tcp tcp_;
  Stage stage_ = Stage::Closed;
  bool isEncrypted_ = false;
  bool isShortOfMemory_ = false;
  bool isRecordTooLarge_ = false;
  uint8_t certificate_[kHashSize] = {};
  TlsSession* tls_ = nullptr;
};

}  // namespace otc::chip
