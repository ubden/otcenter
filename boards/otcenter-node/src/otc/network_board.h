// The part of a board that is the same on every chip: the link and the download over two
// connections.
#pragma once

#include "board.h"
#include "connection.h"
#include "http.h"

namespace otc {

class NetworkBoard : public Board {
 public:
  NetworkBoard(Connection& link, Connection& download) : link_(link), download_(download) {}

  void openLink(const LinkTarget& target) override {
    link_.open(target.host, target.port, target.certificate);
  }
  LinkState linkState() override { return link_.state(); }
  int readLink(uint8_t* out, size_t capacity) override { return link_.read(out, capacity); }
  int writeLink(const uint8_t* bytes, size_t size) override { return link_.write(bytes, size); }
  void closeLink() override { link_.close(); }

  bool openDownload(const char* url, const uint8_t certificate[kHashSize]) override {
    return download_.open(url, certificate);
  }
  Fetch readDownload(uint8_t* out, size_t capacity, size_t& size) override {
    return download_.read(out, capacity, size);
  }
  void closeDownload() override { download_.close(); }

 protected:
  ~NetworkBoard() = default;

 private:
  Connection& link_;
  HttpDownload download_;
};

}  // namespace otc
