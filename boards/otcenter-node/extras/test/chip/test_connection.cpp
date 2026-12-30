// What both chips must do in the same way: the connections, the download, the Wi-Fi.
#include <cstring>

#include "OtcNode.h"
#include "check.h"
#include "chip.h"
#include "otc/text.h"
#include "otcenter_config.h"

namespace {

using otc::Fetch;
using otc::LinkState;

otc::Board& board() { return otc::chip::board(); }

std::vector<uint8_t> hashOf(const std::string& text) {
  std::vector<uint8_t> hash(32);
  Sha256 sha;
  sha.begin();
  sha.add(reinterpret_cast<const uint8_t*>(text.data()), text.size());
  sha.end(hash.data());
  return hash;
}

#if defined(ESP8266)
std::string record(char kind, const std::string& content) {
  std::string out(1, kind);
  out += static_cast<char>(content.size() >> 8);
  out += static_cast<char>(content.size());
  return out + content;
}
// What a server says that shows its certificate and one of an authority behind it.
std::string greeting(const std::string& certificate) {
  return record('C', certificate) + record('C', "certificate of the authority") + record('E', "");
}
// OTCenter puts no more than this into one record.
std::string content(const std::string& text) {
  constexpr size_t kMost = 4096 - 5;
  if (text.size() <= kMost) return record('D', text);
  return record('D', text.substr(0, kMost)) + content(text.substr(kMost));
}
#else
std::string greeting(const std::string&) { return ""; }
std::string content(const std::string& text) { return text; }
#endif

void begin() {
  chip = {};
  chip.server.endsThen = false;
}

LinkState open(const char* host, const std::vector<uint8_t>* certificate) {
  board().closeLink();
  otc::LinkTarget target;
  target.host = host;
  target.port = 8883;
  target.certificate = certificate ? certificate->data() : nullptr;
  board().openLink(target);
  LinkState state = LinkState::Opening;
  for (int i = 0; i < 50 && state == LinkState::Opening; ++i) {
    state = board().linkState();
    network();
  }
  return state;
}

std::string readAll() {
  std::string all;
  uint8_t piece[30];
  for (int i = 0; i < 2000; ++i) {
    const int size = board().readLink(piece, sizeof piece);
    if (size < 0) return all + "|";
    all.append(reinterpret_cast<char*>(piece), static_cast<size_t>(size));
    network();
  }
  return all;
}

struct Fetched {
  Fetch end = Fetch::Waiting;
  std::string file;
};

Fetched download(const char* url, const std::vector<uint8_t>& certificate) {
  Fetched result;
  if (!board().openDownload(url, certificate.data())) return result;
  uint8_t piece[1024];
  for (int i = 0; i < 5000; ++i) {
    size_t size = 0;
    const Fetch fetch = board().readDownload(piece, sizeof piece, size);
    network();
    if (fetch == Fetch::Data) result.file.append(reinterpret_cast<char*>(piece), size);
    if (fetch == Fetch::End || fetch == Fetch::Failed) {
      result.end = fetch;
      break;
    }
  }
  board().closeDownload();
  return result;
}

}  // namespace

TEST(a_plain_link_carries_bytes) {
  begin();
  CHECK(open("10.0.1.5", nullptr) == LinkState::Open);
  CHECK(board().writeLink(reinterpret_cast<const uint8_t*>("hello"), 5) == 5);
  CHECK(chip.server.received == "hello");
  std::string text;
  for (int i = 0; i < 1000; ++i) text += std::to_string(i) + ",";
  chip.server.answer = text;
  CHECK(readAll() == text);
  // Everything that came before the end is still read.
  chip.server.answer = text;
  chip.server.endsThen = true;
  CHECK(readAll() == text + "|");
  CHECK(board().linkState() == LinkState::Closed);
  CHECK(board().writeLink(reinterpret_cast<const uint8_t*>("x"), 1) == -1);
}

TEST(an_encrypted_link_needs_the_right_certificate) {
  begin();
  const std::vector<uint8_t> right = hashOf(chip.server.certificate);
  chip.server.answer = greeting(chip.server.certificate);
  CHECK(open("10.0.1.5", &right) == LinkState::Open);
  // TLS sends names of servers, never addresses.
  CHECK(chip.server.nameInTls.empty());
  chip.server.received.clear();
  CHECK(board().writeLink(reinterpret_cast<const uint8_t*>("hello"), 5) == 5);
  CHECK(chip.server.received == content("hello"));
  chip.server.answer = content("world") + content("!");
  CHECK(readAll() == "world!");
  board().closeLink();

  begin();
  const std::vector<uint8_t> other = hashOf("another certificate");
  chip.server.answer = greeting(chip.server.certificate);
  CHECK(open("10.0.1.5", &other) == LinkState::Closed);
  // Not even when the right one stands behind it in the chain.
  begin();
  const std::vector<uint8_t> authority = hashOf("certificate of the authority");
  chip.server.answer = greeting(chip.server.certificate);
  CHECK(open("10.0.1.5", &authority) == LinkState::Closed);
  CHECK(board().writeLink(reinterpret_cast<const uint8_t*>("x"), 1) == -1);
  CHECK(chip.server.received.find('x') == std::string::npos);
}

TEST(a_link_that_cannot_open_says_so) {
  begin();
  chip.server.isListening = false;
  CHECK(open("10.0.1.5", nullptr) == LinkState::Closed);
  begin();
  CHECK(open("no-server-for-names", nullptr) == LinkState::Closed);
  CHECK(open(std::string(200, 'a').c_str(), nullptr) == LinkState::Closed);
}

TEST(a_name_is_asked_without_waiting) {
  begin();
  chip.isAnswerLate = true;
  chip.server.isListening = true;
  CHECK(open("broker", nullptr) == LinkState::Opening);
  // Given up, and asked again before the first answer has come: the old question is not lost.
  CHECK(open("broker", nullptr) == LinkState::Opening);
  answerNames();
  CHECK(board().linkState() == LinkState::Opening);
  for (int i = 0; i < 20 && board().linkState() == LinkState::Opening; ++i) {
    answerNames();
    network();
  }
  CHECK(board().linkState() == LinkState::Open);

  chip.server.isNameKnown = false;
  CHECK(open("unknown", nullptr) == LinkState::Opening);
  answerNames();
  CHECK(board().linkState() == LinkState::Closed);
}

TEST(a_download_comes_from_the_right_server_only) {
  begin();
  const std::vector<uint8_t> right = hashOf(chip.server.certificate);
  std::string file;
  for (int i = 0; i < 5000; ++i) file += static_cast<char>(i * 7);
  const std::string head = "HTTP/1.1 200 OK\r\nContent-Length: " + std::to_string(file.size()) + "\r\n\r\n";
  chip.server.answer = greeting(chip.server.certificate) + content(head + file.substr(0, 100)) + content(file.substr(100));
  Fetched got = download("https://10.0.1.5:8443/iot/v1/files/ab", right);
  CHECK(got.end == Fetch::End && got.file == file);
  CHECK(chip.server.received.find("GET /iot/v1/files/ab HTTP/1.1\r\n") != std::string::npos);

  chip.server.answer = greeting(chip.server.certificate) + content(head + file);
  got = download("https://10.0.1.5:8443/iot/v1/files/ab", hashOf("x"));
  CHECK(got.end == Fetch::Failed && got.file.empty());
  CHECK(chip.server.received.find("GET") == std::string::npos);

  chip.server.answer = greeting(chip.server.certificate) + content(head + file.substr(0, 4000));
  chip.server.endsThen = true;
  CHECK(download("https://10.0.1.5:8443/x", right).end == Fetch::Failed);
  CHECK(!board().openDownload("http://10.0.1.5/x", right.data()));
}

TEST(the_board_checks_signatures_and_hashes) {
  begin();
  const SigningKey key;
  const std::string text = "a job";
  const std::vector<uint8_t> der = key.sign(text);
  uint8_t plain[64];
  CHECK(otc::readDerSignature(der.data(), der.size(), plain));
  uint8_t hash[32];
  board().beginHash();
  board().addToHash(reinterpret_cast<const uint8_t*>("old"), 3);
  board().beginHash();
  board().addToHash(reinterpret_cast<const uint8_t*>(text.data()), 2);
  board().addToHash(reinterpret_cast<const uint8_t*>(text.data()) + 2, text.size() - 2);
  board().endHash(hash);
  CHECK(memcmp(hash, hashOf(text).data(), 32) == 0);
  CHECK(board().isSigned(key.publicKey(), hash, plain));
  hash[5] ^= 1;
  CHECK(!board().isSigned(key.publicKey(), hash, plain));
}

TEST(the_wifi_password_is_not_stored_again) {
  begin();
  OtcNode node;
  node.joinWifi("hall", "secret");
  CHECK((chip.wifi == std::vector<std::string>{"do not keep", "station", "begin hall secret"}));
  chip.wifi.clear();
  chip.hasAddress = false;
  CHECK(!node.hasNetwork());
  for (int i = 0; i < 70; ++i) {
    chip.tick += 1000;
    node.loop();
  }
  CHECK((chip.wifi == std::vector<std::string>{"again", "again"}));
  chip.hasAddress = true;
  CHECK(node.hasNetwork());
  char address[46];
  board().address(address, sizeof address);
  CHECK(strcmp(address, "192.168.0.51") == 0);
}

// A person who forgets to fill in the copy gets a message and no unencrypted connection.
TEST(the_example_settings_are_refused_with_a_reason) {
  begin();
  OtcNode node;
  CHECK(!node.begin(exampleConfig()));
  CHECK(strstr(node.problem(), "certificate of the broker") != nullptr);
}
