// A board that runs on this computer: real TCP and HTTPS, files instead of the flash. It exists
// to prove the portable part against the driver, the server and the broker of OTCenter.
// It cannot connect to a broker with TLS.
//
//   host_board <folder> port=1883 name=dolum-1 chip=esp32s3 mac=34:85:18:00:11:22 rev=2
//              key=<130 digits> certificate=<64 digits> [password=...] [health=60000]
//              [trial=180000] [start=2000] [cutoff=<elf>]
//
// The folder holds the program that runs: ota_0.bin, or program.bin for an ESP8266. A program
// whose ELF hash is `cutoff` never gets a network, as one with a wrong Wi-Fi password would.
// Lines on the standard input change the pins: "level 4 0", "analog 34 1700", "write 25 1",
// "tell mcp1.3 0". The end of the input ends the board without a goodbye, like a pulled plug.
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <bcrypt.h>
#include <winhttp.h>
#include <wincrypt.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <map>
#include <memory>
#include <mutex>
#include <string>
#include <thread>
#include <vector>

#include "otc/node.h"
#include "otc/text.h"
#include "windows_crypto.h"

namespace {

using Bytes = std::vector<uint8_t>;

std::map<std::string, std::string> options;

std::string option(const char* name, const char* otherwise = "") {
  const auto found = options.find(name);
  return found == options.end() ? otherwise : found->second;
}

uint32_t number(const char* name, uint32_t otherwise) {
  const std::string text = option(name);
  return text.empty() ? otherwise : static_cast<uint32_t>(strtoul(text.c_str(), nullptr, 10));
}

bool readFile(const std::string& path, Bytes& out) {
  FILE* file = nullptr;
  if (fopen_s(&file, path.c_str(), "rb") != 0) return false;
  out.clear();
  uint8_t piece[4096];
  for (size_t n; (n = fread(piece, 1, sizeof piece, file)) > 0;) out.insert(out.end(), piece, piece + n);
  fclose(file);
  return true;
}

bool writeFile(const std::string& path, const uint8_t* bytes, size_t size) {
  FILE* file = nullptr;
  if (fopen_s(&file, path.c_str(), "wb") != 0) return false;
  const bool isWritten = fwrite(bytes, 1, size, file) == size;
  return fclose(file) == 0 && isWritten;
}

// A download on a thread of its own, because WinHTTP waits.
class HttpsDownload {
 public:
  HttpsDownload(const std::string& url, const uint8_t certificate[32]) : url_(url) {
    memcpy(certificate_, certificate, 32);
    worker_ = std::thread([this] { work(); });
  }
  ~HttpsDownload() {
    {
      const std::lock_guard<std::mutex> lock(mutex_);
      isUnwanted_ = true;
    }
    worker_.join();
  }

  otc::Fetch read(uint8_t* out, size_t capacity, size_t& size) {
    const std::lock_guard<std::mutex> lock(mutex_);
    if (waiting_.empty()) return isOver_ ? (isWhole_ ? otc::Fetch::End : otc::Fetch::Failed) : otc::Fetch::Waiting;
    size = waiting_.size() < capacity ? waiting_.size() : capacity;
    for (size_t i = 0; i < size; ++i) {
      out[i] = waiting_.front();
      waiting_.pop_front();
    }
    return otc::Fetch::Data;
  }

 private:
  // Just before the request goes out: the last moment to look at the certificate.
  static void CALLBACK onStatus(HINTERNET request, DWORD_PTR context, DWORD status, LPVOID, DWORD) {
    if (status != WINHTTP_CALLBACK_STATUS_SENDING_REQUEST) return;
    auto* self = reinterpret_cast<HttpsDownload*>(context);
    PCCERT_CONTEXT shown = nullptr;
    DWORD size = sizeof shown;
    self->isRight_ = false;
    if (WinHttpQueryOption(request, WINHTTP_OPTION_SERVER_CERT_CONTEXT, &shown, &size)) {
      uint8_t hash[32];
      Sha256 sha;
      sha.begin();
      sha.add(shown->pbCertEncoded, shown->cbCertEncoded);
      sha.end(hash);
      self->isRight_ = memcmp(hash, self->certificate_, 32) == 0;
      CertFreeCertificateContext(shown);
    }
    if (!self->isRight_) WinHttpCloseHandle(request);
  }

  bool fetch(HINTERNET session) {
    const std::wstring url(url_.begin(), url_.end());
    wchar_t host[256];
    wchar_t path[512];
    URL_COMPONENTS parts = {};
    parts.dwStructSize = sizeof parts;
    parts.lpszHostName = host;
    parts.dwHostNameLength = 256;
    parts.lpszUrlPath = path;
    parts.dwUrlPathLength = 512;
    if (!WinHttpCrackUrl(url.c_str(), 0, 0, &parts) || parts.nScheme != INTERNET_SCHEME_HTTPS) return false;
    HINTERNET connection = WinHttpConnect(session, host, parts.nPort, 0);
    if (!connection) return false;
    HINTERNET request = WinHttpOpenRequest(connection, L"GET", path, nullptr, nullptr, nullptr, WINHTTP_FLAG_SECURE);
    // Whoever signed the certificate does not matter: only its bytes count.
    DWORD ignored = SECURITY_FLAG_IGNORE_UNKNOWN_CA | SECURITY_FLAG_IGNORE_CERT_DATE_INVALID |
                    SECURITY_FLAG_IGNORE_CERT_CN_INVALID | SECURITY_FLAG_IGNORE_CERT_WRONG_USAGE;
    DWORD disabled = WINHTTP_DISABLE_REDIRECTS;
    WinHttpSetOption(request, WINHTTP_OPTION_SECURITY_FLAGS, &ignored, sizeof ignored);
    WinHttpSetOption(request, WINHTTP_OPTION_DISABLE_FEATURE, &disabled, sizeof disabled);
    WinHttpSetStatusCallback(request, onStatus, WINHTTP_CALLBACK_FLAG_SEND_REQUEST, 0);
    const bool isAnswered = WinHttpSendRequest(request, nullptr, 0, nullptr, 0, 0, reinterpret_cast<DWORD_PTR>(this)) &&
                            WinHttpReceiveResponse(request, nullptr);
    bool isWhole = isAnswered && isRight_ && query(request, WINHTTP_QUERY_STATUS_CODE) == 200;
    const DWORD announced = isWhole ? query(request, WINHTTP_QUERY_CONTENT_LENGTH) : 0;
    DWORD received = 0;
    while (isWhole) {
      uint8_t piece[4096];
      DWORD size = 0;
      if (!WinHttpReadData(request, piece, sizeof piece, &size)) isWhole = false;
      if (size == 0) break;
      received += size;
      const std::lock_guard<std::mutex> lock(mutex_);
      if (isUnwanted_) isWhole = false;
      waiting_.insert(waiting_.end(), piece, piece + size);
    }
    // The callback has closed it already when the certificate was wrong.
    if (isRight_ || isAnswered) WinHttpCloseHandle(request);
    WinHttpCloseHandle(connection);
    return isWhole && received == announced;
  }

  static DWORD query(HINTERNET request, DWORD what) {
    DWORD value = 0;
    DWORD size = sizeof value;
    WinHttpQueryHeaders(request, what | WINHTTP_QUERY_FLAG_NUMBER, nullptr, &value, &size, nullptr);
    return value;
  }

  void work() {
    HINTERNET session = WinHttpOpen(L"node", WINHTTP_ACCESS_TYPE_NO_PROXY, nullptr, nullptr, 0);
    const bool isWhole = session && fetch(session);
    if (session) WinHttpCloseHandle(session);
    const std::lock_guard<std::mutex> lock(mutex_);
    isWhole_ = isWhole;
    isOver_ = true;
  }

  std::string url_;
  uint8_t certificate_[32];
  std::thread worker_;
  std::mutex mutex_;
  std::deque<uint8_t> waiting_;
  bool isRight_ = false;
  bool isWhole_ = false;
  bool isOver_ = false;
  bool isUnwanted_ = false;
};

class HostBoard final : public otc::Board {
 public:
  explicit HostBoard(std::string folder) : folder_(std::move(folder)) {}

  bool isRestarted = false;

  // What the bootloader does.
  void start(const char* cause) {
    Bytes data;
    if (!readFile(path("boot"), data) || data.size() != 2) data = {0, kValid};
    slot_ = data[0];
    if (data[1] == kNew) {
      data[1] = kPending;
    } else if (data[1] == kPending) {
      // It had its one start.
      data = {static_cast<uint8_t>(slot_ ^ 1), kValid};
      slot_ = data[0];
    }
    state_ = data[1];
    writeFile(path("boot"), data.data(), 2);
    if (isSmall() && readFile(path("staged.bin"), data)) {
      // eboot copies the program over the old one; the core has set the mode of this flash.
      data[2] = 0;
      writeFile(path("program.bin"), data.data(), data.size());
      DeleteFileA(path("staged.bin").c_str());
    }
    if (!readFile(program(slot_), running_)) {
      fprintf(stderr, "no program in %s\n", program(slot_).c_str());
      exit(2);
    }
    cause_ = cause;
    startedAt_ = GetTickCount();
    isRestarted = false;
    isEnded_ = false;
    printf("start slot=%u state=%u\n", slot_, state_);
    fflush(stdout);
  }

  void change(const std::string& line) {
    char what[16];
    char pin[32];
    double value = 0;
    if (sscanf_s(line.c_str(), "%15s %31s %lf", what, 16u, pin, 32u, &value) != 3) return;
    if (strcmp(what, "level") == 0) levels[atoi(pin)] = static_cast<int>(value);
    if (strcmp(what, "analog") == 0) measured[atoi(pin)] = value;
    if (strcmp(what, "write") == 0) node->write(static_cast<uint8_t>(atoi(pin)), value != 0);
    if (strcmp(what, "tell") == 0) node->tell(pin, value);
  }

  std::map<int, int> levels = {{4, 1}, {5, 0}};
  std::map<int, double> measured = {{34, 1650}};
  otc::Node* node = nullptr;

  uint32_t milliseconds() override { return GetTickCount() - startedAt_; }
  bool utc(int64_t& seconds) override {
    FILETIME now;
    GetSystemTimeAsFileTime(&now);
    const uint64_t ticks = static_cast<uint64_t>(now.dwHighDateTime) << 32 | now.dwLowDateTime;
    seconds = static_cast<int64_t>(ticks / 10000000) - 11644473600;
    return true;
  }
  void random(uint8_t* out, size_t size) override {
    BCryptGenRandom(nullptr, out, static_cast<ULONG>(size), BCRYPT_USE_SYSTEM_PREFERRED_RNG);
  }
  void pause(uint32_t milliseconds) override { Sleep(milliseconds); }
  void startWatchdog() override {}
  void feedWatchdog() override {}

  bool hasNetwork() override {
    uint8_t cutoff[32];
    return !otc::readHex(option("cutoff"), cutoff, 32) || memcmp(cutoff, &running_[0xB0], 32) != 0;
  }
  void openLink(const otc::LinkTarget& target) override {
    closeLink();
    if (target.certificate) return;
    link_ = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    u_long isNonBlocking = 1;
    ioctlsocket(link_, FIONBIO, &isNonBlocking);
    sockaddr_in address = {};
    address.sin_family = AF_INET;
    address.sin_port = htons(target.port);
    inet_pton(AF_INET, target.host, &address.sin_addr);
    connect(link_, reinterpret_cast<sockaddr*>(&address), sizeof address);
  }
  otc::LinkState linkState() override {
    if (link_ == INVALID_SOCKET) return otc::LinkState::Closed;
    fd_set writable;
    fd_set broken;
    FD_ZERO(&writable);
    FD_ZERO(&broken);
    FD_SET(link_, &writable);
    FD_SET(link_, &broken);
    const timeval none = {};
    select(0, nullptr, &writable, &broken, &none);
    if (FD_ISSET(link_, &broken)) return otc::LinkState::Closed;
    // A full buffer also looks like an attempt to connect; the client only asks for that then.
    return FD_ISSET(link_, &writable) ? otc::LinkState::Open : otc::LinkState::Opening;
  }
  int readLink(uint8_t* out, size_t capacity) override {
    const int size = recv(link_, reinterpret_cast<char*>(out), static_cast<int>(capacity), 0);
    if (size > 0) return size;
    return size < 0 && WSAGetLastError() == WSAEWOULDBLOCK ? 0 : -1;
  }
  int writeLink(const uint8_t* bytes, size_t size) override {
    const int taken = send(link_, reinterpret_cast<const char*>(bytes), static_cast<int>(size), 0);
    if (taken >= 0) return taken;
    return WSAGetLastError() == WSAEWOULDBLOCK ? 0 : -1;
  }
  void closeLink() override {
    if (link_ != INVALID_SOCKET) closesocket(link_);
    link_ = INVALID_SOCKET;
  }

  void beginHash() override { hash_.begin(); }
  void addToHash(const uint8_t* bytes, size_t size) override { hash_.add(bytes, size); }
  void endHash(uint8_t out[32]) override { hash_.end(out); }
  bool isSigned(const uint8_t key[65], const uint8_t hash[32], const uint8_t signature[64]) override {
    return verifyP256(key, hash, signature);
  }

  bool openDownload(const char* url, const uint8_t certificate[32]) override {
    download_ = std::make_unique<HttpsDownload>(url, certificate);
    return true;
  }
  otc::Fetch readDownload(uint8_t* out, size_t capacity, size_t& size) override {
    return download_ ? download_->read(out, capacity, size) : otc::Fetch::Failed;
  }
  void closeDownload() override { download_.reset(); }

  uint32_t programRoom() override { return isSmall() ? 0x80000 : 0x1E0000; }
  bool beginProgram(uint32_t) override {
    free_.clear();
    isEnded_ = false;
    return true;
  }
  bool writeProgram(const uint8_t* bytes, size_t size) override {
    free_.insert(free_.end(), bytes, bytes + size);
    return true;
  }
  bool endProgram() override {
    isEnded_ = writeFile(isSmall() ? path("received.bin") : program(slot_ ^ 1), free_.data(), free_.size());
    return isEnded_;
  }
  void dropProgram() override { isEnded_ = false; }
  bool selectProgram() override {
    if (!isEnded_) return false;
    if (isSmall()) return MoveFileExA(path("received.bin").c_str(), path("staged.bin").c_str(), MOVEFILE_REPLACE_EXISTING);
    const uint8_t data[] = {static_cast<uint8_t>(slot_ ^ 1), kNew};
    return writeFile(path("boot"), data, 2);
  }

  bool confirmProgram() override {
    state_ = kValid;
    const uint8_t data[] = {slot_, state_};
    return writeFile(path("boot"), data, 2);
  }
  bool readRunningProgram(uint32_t at, uint8_t* out, size_t size) override {
    if (at + size > running_.size()) return false;
    memcpy(out, &running_[at], size);
    return true;
  }
  void restart() override { isRestarted = true; }
  // The bootloader does it, because the program is still pending.
  void returnToOldProgram() override { isRestarted = true; }

  otc::Stored readRecord(uint8_t which, uint8_t* out, size_t size) override {
    Bytes data;
    if (!readFile(path(which ? "record1" : "record0"), data)) return otc::Stored::Nothing;
    if (data.size() != size) return otc::Stored::Failed;
    memcpy(out, data.data(), size);
    return otc::Stored::Found;
  }
  bool writeRecord(uint8_t which, const uint8_t* bytes, size_t size) override {
    return writeFile(path(which ? "record1" : "record0"), bytes, size);
  }

  void describe(otc::Facts& facts) override {
    otc::copyText(facts.chip, sizeof facts.chip, option("chip", "esp32s3"));
    otc::copyText(facts.mac, sizeof facts.mac, option("mac"));
    facts.revision = option("rev").empty() ? -1 : static_cast<int32_t>(number("rev", 0));
    if (isSmall()) return;
    const auto text = [&](size_t at) { return reinterpret_cast<const char*>(&running_[at]); };
    otc::copyText(facts.version, sizeof facts.version, std::string_view(text(0x30), strnlen(text(0x30), 32)));
    otc::copyText(facts.project, sizeof facts.project, std::string_view(text(0x50), strnlen(text(0x50), 32)));
    otc::copyText(facts.slot, sizeof facts.slot, slot_ ? "ota_1" : "ota_0");
    facts.hasElf = true;
    memcpy(facts.elf, &running_[0xB0], 32);
    facts.canReturn = true;
    facts.onTrial = state_ == kPending;
  }
  void measure(otc::Health& health) override {
    health.heap = isSmall() ? 28000 : 182000;
    if (!isSmall()) {
      health.heapMinimum = 141000;
      health.largestBlock = 110000;
    }
    health.signal = -61;
    health.reset = strcmp(cause_, "power") == 0 ? otc::Reset::PowerOn : otc::Reset::Software;
  }
  void address(char* out, size_t capacity) override {
    otc::copyText(out, capacity, isSmall() ? "10.0.4.18" : "10.0.4.17");
  }

  void pinName(uint8_t pin, char* out, size_t capacity) override { sprintf_s(out, capacity, "GPIO%u", pin); }
  int readLevel(uint8_t pin) override {
    const auto found = levels.find(pin);
    return found == levels.end() ? -1 : found->second;
  }
  void writeLevel(uint8_t, bool) override {}
  bool readAnalog(uint8_t pin, double& value) override {
    const auto found = measured.find(pin);
    if (found == measured.end()) return false;
    value = found->second;
    return true;
  }
  const char* analogUnit(uint8_t) override { return "mV"; }

  bool isSmall() const { return option("chip") == "esp8266"; }

 private:
  enum : uint8_t { kValid = 0, kNew = 1, kPending = 2 };

  std::string path(const char* name) const { return folder_ + "/" + name; }
  std::string program(int slot) const {
    if (isSmall()) return path("program.bin");
    return path(slot ? "ota_1.bin" : "ota_0.bin");
  }

  std::string folder_;
  uint8_t slot_ = 0;
  uint8_t state_ = kValid;
  const char* cause_ = "";
  uint32_t startedAt_ = 0;
  Bytes running_;
  Bytes free_;
  bool isEnded_ = false;
  SOCKET link_ = INVALID_SOCKET;
  Sha256 hash_;
  std::unique_ptr<HttpsDownload> download_;
};

std::mutex inputMutex;
std::deque<std::string> input;

void readInput() {
  char line[200];
  while (fgets(line, sizeof line, stdin)) {
    const std::lock_guard<std::mutex> lock(inputMutex);
    input.push_back(line);
  }
  ExitProcess(0);
}

}  // namespace

int main(int count, char** arguments) {
  if (count < 2) return 2;
  for (int i = 2; i < count; ++i) {
    const std::string text = arguments[i];
    const size_t equals = text.find('=');
    if (equals == std::string::npos) return 2;
    options[text.substr(0, equals)] = text.substr(equals + 1);
  }
  WSADATA data;
  if (WSAStartup(MAKEWORD(2, 2), &data) != 0) return 1;
  std::thread(readInput).detach();

  const std::string name = option("name", "dolum-1");
  const std::string password = option("password");
  const std::string key = option("key");
  const std::string certificate = option("certificate");
  otc::Config config;
  config.name = name.c_str();
  config.password = password.empty() ? nullptr : password.c_str();
  config.broker = "127.0.0.1";
  config.port = static_cast<uint16_t>(number("port", 1883));
  config.loadKey = key.empty() ? nullptr : key.c_str();
  config.loadCertificate = certificate.empty() ? nullptr : certificate.c_str();
  otc::Pace pace;
  pace.health = number("health", pace.health);
  pace.trial = number("trial", pace.trial);

  HostBoard board(arguments[1]);
  for (const char* cause = "power";; cause = "software") {
    board.start(cause);
    if (board.isSmall()) {
      config.project = "sicaklik";
      config.version = "1.4.0";
    }
    const auto node = std::make_unique<otc::Node>(board, pace);
    board.node = node.get();
    if (board.isSmall()) {
      board.levels[4] = 0;
      node->input(4, "Fan");
    } else {
      node->input(4, "Kapı");
      node->input(5, "Şişe sensörü");
      node->used(21, "I2C SDA");
      node->used(22, "I2C SCL");
      node->input(27);
      node->analog(34, "Basınç");
      node->output(25, "Vana");
      node->external("mcp1.3", otc::Direction::Out, "Lamba");
      node->write(25, false);
      node->tell("mcp1.3", 1);
    }
    if (!node->begin(config)) fprintf(stderr, "%s\n", node->problem());
    std::string problem;
    while (!board.isRestarted) {
      node->loop();
      if (problem != node->problem()) fprintf(stderr, "problem: %s\n", (problem = node->problem()).c_str());
      Sleep(5);
      const std::lock_guard<std::mutex> lock(inputMutex);
      for (; !input.empty(); input.pop_front()) board.change(input.front());
    }
    Sleep(number("start", 2000));
  }
}
