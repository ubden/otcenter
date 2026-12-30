// One connection with TCP or TLS. Each chip family brings its own; the functions mean the same
// as those for the link in board.h and wait no longer than they do.
#pragma once

#include <cstddef>
#include <cstdint>

#include "board.h"

namespace otc {

class Connection {
 public:
  // Ends the connection before, if there is one. All arguments are only valid during the call.
  // `certificate` is the SHA-256 that the server must show, or null for a plain connection.
  virtual void open(const char* host, uint16_t port, const uint8_t* certificate) = 0;
  virtual LinkState state() = 0;
  virtual int read(uint8_t* out, size_t capacity) = 0;
  virtual int write(const uint8_t* bytes, size_t size) = 0;
  virtual void close() = 0;

 protected:
  ~Connection() = default;
};

// Whether `host` is an address like "10.0.1.5" and not a name. TLS sends only names.
inline bool isAddress(const char* host) {
  if (!host[0]) return false;
  for (; *host; ++host) {
    if (*host != '.' && (*host < '0' || *host > '9')) return false;
  }
  return true;
}

}  // namespace otc
