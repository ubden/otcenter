// The HTTP client and the rule for joining the Wi-Fi again.
#include <cstring>
#include <string>

#include "check.h"
#include "otc/http.h"
#include "otc/rejoin.h"

namespace {

class FakeConnection final : public otc::Connection {
 public:
  std::string host;
  int port = 0;
  std::string answer;       // What the server sends.
  std::string sent;
  size_t readAtOnce = 7;
  size_t writeAtOnce = 5;
  bool isReachable = true;
  bool isOpen = false;
  int openings = 0;

  void open(const char* name, uint16_t number, const uint8_t* certificate) override {
    host = name;
    port = number;
    isOpen = isReachable && certificate != nullptr;
    ++openings;
  }
  otc::LinkState state() override { return isOpen ? otc::LinkState::Open : otc::LinkState::Closed; }
  int read(uint8_t* out, size_t capacity) override {
    if (!isOpen || answer.empty()) return -1;
    if (++calls_ % 3 == 0) return 0;
    size_t size = answer.size() < readAtOnce ? answer.size() : readAtOnce;
    if (size > capacity) size = capacity;
    memcpy(out, answer.data(), size);
    answer.erase(0, size);
    return static_cast<int>(size);
  }
  int write(const uint8_t* bytes, size_t size) override {
    if (!isOpen) return -1;
    if (size > writeAtOnce) size = writeAtOnce;
    sent.append(reinterpret_cast<const char*>(bytes), size);
    return static_cast<int>(size);
  }
  void close() override { isOpen = false; }

 private:
  int calls_ = 0;
};

const uint8_t kCertificate[32] = {1};

struct Result {
  std::string file;
  bool isWhole = false;
};

Result fetch(FakeConnection& connection, const char* url, size_t capacity = 16) {
  otc::HttpDownload download(connection);
  Result result;
  if (!download.open(url, kCertificate)) return result;
  uint8_t piece[64];
  for (int i = 0; i < 10000; ++i) {
    size_t size = 0;
    const otc::Fetch fetched = download.read(piece, capacity, size);
    if (fetched == otc::Fetch::Data) {
      CHECK(size > 0 && size <= capacity);
      result.file.append(reinterpret_cast<char*>(piece), size);
    } else if (fetched != otc::Fetch::Waiting) {
      result.isWhole = fetched == otc::Fetch::End;
      size = 0;
      CHECK(download.read(piece, capacity, size) == fetched);
      break;
    }
  }
  download.close();
  CHECK(!connection.isOpen);
  return result;
}

bool isTaken(const std::string& answer, const std::string& file) {
  for (size_t atOnce : {1, 7, 1000}) {
    FakeConnection connection;
    connection.answer = answer;
    connection.readAtOnce = atOnce;
    const Result result = fetch(connection, "https://a/b");
    if (!result.isWhole || result.file != file) return false;
  }
  return true;
}

bool isRefused(const std::string& answer) {
  for (size_t atOnce : {1, 7, 1000}) {
    FakeConnection connection;
    connection.answer = answer;
    connection.readAtOnce = atOnce;
    if (fetch(connection, "https://a/b").isWhole) return false;
  }
  return true;
}

bool isUsable(const std::string& url) {
  FakeConnection connection;
  otc::HttpDownload download(connection);
  return download.open(url.c_str(), kCertificate) && connection.openings == 1;
}

}  // namespace

TEST(a_download_asks_for_the_file) {
  FakeConnection connection;
  connection.answer = "HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello";
  const Result result = fetch(connection, "https://10.0.1.5:8471/iot/v1/files/ab?x=1");
  CHECK(result.isWhole && result.file == "hello");
  CHECK(connection.host == "10.0.1.5" && connection.port == 8471);
  CHECK(connection.sent == "GET /iot/v1/files/ab?x=1 HTTP/1.1\r\nHost: 10.0.1.5:8471\r\nConnection: close\r\n\r\n");
}

TEST(a_download_takes_only_a_plain_answer) {
  CHECK(isTaken("HTTP/1.1 200 OK\r\nServer: x\r\ncontent-LENGTH: \t3 \r\n\r\nabc", "abc"));
  CHECK(isTaken("HTTP/1.0 200\nContent-Length: 3\n\nabc", "abc"));
  CHECK(isTaken("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n", ""));
  CHECK(isTaken("HTTP/1.1 200 OK\r\nX: " + std::string(500, 'y') + "\r\nContent-Length: 3\r\n\r\nabc", "abc"));
  // Bytes behind the announced end do not belong to the file.
  CHECK(isTaken("HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabcdef", "abc"));

  CHECK(isRefused("HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nabc"));
  CHECK(isRefused("HTTP/1.1 200 OK\r\n\r\nabc"));
  CHECK(isRefused("HTTP/1.1 302 Found\r\nLocation: https://b/\r\nContent-Length: 3\r\n\r\nabc"));
  CHECK(isRefused("HTTP/1.1 206 Partial\r\nContent-Length: 3\r\n\r\nabc"));
  CHECK(isRefused("HTTP/1.1 2000 OK\r\nContent-Length: 3\r\n\r\nabc"));
  CHECK(isRefused("HTTP/1.1 200 OK\r\nContent-Length: 3\r\nContent-Length: 3\r\n\r\nabc"));
  CHECK(isRefused("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Length: 3\r\n\r\nabc"));
  for (const char* length : {"", "-3", "+3", "3x", "0x3", "4294967296", "3, 3"}) {
    CHECK(isRefused(std::string("HTTP/1.1 200 OK\r\nContent-Length: ") + length + "\r\n\r\nabc"));
  }
  CHECK(isRefused("HTTP/1.1 200 OK\r\nContent-Length: " + std::string(90, '0') + "3\r\n\r\nabc"));
  CHECK(isRefused("HTTP/1.1 200 OK\r\nX: " + std::string(5000, 'y') + "\r\nContent-Length: 3\r\n\r\nabc"));
  CHECK(isRefused("SSH-2.0-x\r\n"));
  CHECK(isRefused(""));
}

TEST(a_download_needs_a_usable_address) {
  CHECK(isUsable("https://a"));
  CHECK(isUsable("https://ot-server.local:8443/x"));
  CHECK(isUsable("https://a/" + std::string(otc::kMaxUrl - 10, 'x')));
  CHECK(!isUsable("https://a/" + std::string(otc::kMaxUrl - 9, 'x')));
  for (const char* url : {"", "http://a/b", "https://", "https:///b", "https://a:0/b", "https://a:/b",
                          "https://a:65536/b", "https://a:b/c", "https://user@a/b", "https://[::1]/b",
                          "https://a/b c", "https://a/b\r\nX: y", "https://a/b#c", "https://a?b"}) {
    CHECK(!isUsable(url));
  }
  CHECK(!isUsable("https://" + std::string(128, 'a') + "/b"));
  CHECK(isUsable("https://" + std::string(127, 'a') + "/b"));
}

TEST(a_download_ends_when_the_server_cannot_be_reached) {
  FakeConnection connection;
  connection.isReachable = false;
  CHECK(!fetch(connection, "https://a/b").isWhole);
}

TEST(an_address_is_no_name) {
  CHECK(otc::isAddress("10.0.1.5"));
  CHECK(!otc::isAddress("ot-server"));
  CHECK(!otc::isAddress("10.0.1.5a"));
  CHECK(!otc::isAddress(""));
}

TEST(the_station_joins_again_after_half_a_minute) {
  otc::Rejoin rejoin;
  CHECK(!rejoin.isDue(100000, false));  // The program looks after its Wi-Fi itself.
  const uint32_t start = 0xFFFFFFFFu - 10000;  // The clock overflows in between.
  rejoin.start(start);
  CHECK(!rejoin.isDue(start + 29999, false));
  CHECK(rejoin.isDue(start + 30000, false));
  CHECK(!rejoin.isDue(start + 30001, false));
  CHECK(!rejoin.isDue(start + 50000, true));
  CHECK(!rejoin.isDue(start + 79999, false));
  CHECK(rejoin.isDue(start + 80000, false));
}
