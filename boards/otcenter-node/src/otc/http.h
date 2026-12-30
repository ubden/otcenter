// Fetches one file with HTTP/1.1 over a Connection. Takes only what the contract promises:
// status 200 and one Content-Length. No redirects, no pieces ("chunked"), no compression.
#pragma once

#include <cstddef>
#include <cstdint>

#include "board.h"
#include "connection.h"
#include "sizes.h"

namespace otc {

class HttpDownload {
 public:
  explicit HttpDownload(Connection& connection) : connection_(connection) {}

  // False when the address cannot be used. It must begin with https://.
  bool open(const char* url, const uint8_t certificate[kHashSize]);
  // As Board::readDownload(). `capacity` must not be 0.
  Fetch read(uint8_t* out, size_t capacity, size_t& size);
  void close();

 private:
  enum class Stage : uint8_t { Closed, Opening, Asking, Status, Fields, Body, Failed };

  Fetch fail();
  bool readUrl(const char* url, char (&host)[128], uint16_t& port);
  // Takes the bytes of the head. Returns how many belong to it; sets the stage.
  size_t readHead(const uint8_t* bytes, size_t size);
  bool takeLine();

  Connection& connection_;
  Stage stage_ = Stage::Closed;
  char request_[kMaxUrl + 80] = "";
  size_t requestSize_ = 0;
  size_t requestSent_ = 0;
  // The beginning of the present line; the rest of a long one is not kept.
  char line_[80] = "";
  size_t lineSize_ = 0;
  size_t headSize_ = 0;
  bool hasLength_ = false;
  uint32_t left_ = 0;
};

}  // namespace otc
