#if defined(ESP32)

#include "connection.h"

#include <cerrno>
#include <cstring>

#include <esp_random.h>
#include <lwip/sockets.h>
#include <mbedtls/sha256.h>
#include <mbedtls/x509_crt.h>

#include "../otc/text.h"

namespace otc::chip {

namespace {

int onRandom(void*, unsigned char* out, size_t size) {
  esp_fill_random(out, size);
  return 0;
}

bool mustWait(int result) {
  return result == MBEDTLS_ERR_SSL_WANT_READ || result == MBEDTLS_ERR_SSL_WANT_WRITE;
}

// mbedTLS goes on by itself as long as it finds packets that it ignores, also before the server has
// shown its certificate. Without a limit a stranger could keep the program in there.
constexpr size_t kAtOnce = 8192;

bool isBusy() { return errno == EAGAIN || errno == EWOULDBLOCK || errno == EINTR; }

}  // namespace

// --- TCP ---

void Esp32Connection::open(const char* host, uint16_t port, const uint8_t* certificate) {
  close();
  if (strlen(host) >= sizeof host_) return;
  // An older question may still be open; it keeps its pointer, but lwIP has copied the name.
  copyText(host_, sizeof host_, host);
  port_ = port;
  isEncrypted_ = certificate != nullptr;
  if (certificate) memcpy(certificate_, certificate, kHashSize);
  isRight_ = false;
  isAsked_ = false;
  stage_ = Stage::Naming;
}

bool Esp32Connection::beginTcp() {
  socket_ = lwip_socket(AF_INET, SOCK_STREAM, 0);
  if (socket_ < 0) return false;
  if (lwip_fcntl(socket_, F_SETFL, O_NONBLOCK) < 0) return false;
  const int on = 1;
  lwip_setsockopt(socket_, IPPROTO_TCP, TCP_NODELAY, &on, sizeof on);
  sockaddr_in server = {};
  server.sin_family = AF_INET;
  server.sin_port = htons(port_);
  server.sin_addr.s_addr = query_.address();
  const int result = lwip_connect(socket_, reinterpret_cast<const sockaddr*>(&server), sizeof server);
  return result == 0 || errno == EINPROGRESS;
}

// 1, 0 when it is not known yet, -1 when the server cannot be reached.
int Esp32Connection::isConnected() {
  fd_set writable;
  FD_ZERO(&writable);
  FD_SET(socket_, &writable);
  timeval now = {};
  const int ready = lwip_select(socket_ + 1, nullptr, &writable, nullptr, &now);
  if (ready == 0) return 0;
  int error = 0;
  socklen_t size = sizeof error;
  if (ready < 0 || lwip_getsockopt(socket_, SOL_SOCKET, SO_ERROR, &error, &size) != 0) return -1;
  return error == 0 ? 1 : -1;
}

LinkState Esp32Connection::state() {
  if (stage_ == Stage::Naming) {
    if (!isAsked_) isAsked_ = query_.ask(host_);
    if (!isAsked_ || query_.state() == NameQuery::State::Asking) return LinkState::Opening;
    if (query_.state() != NameQuery::State::Found || !beginTcp()) {
      close();
      return LinkState::Closed;
    }
    stage_ = Stage::Connecting;
  }
  if (stage_ == Stage::Connecting) {
    const int result = isConnected();
    if (result == 0) return LinkState::Opening;
    if (result < 0 || (isEncrypted_ && !beginTls())) {
      close();
      return LinkState::Closed;
    }
    stage_ = isEncrypted_ ? Stage::Greeting : Stage::Open;
  }
  if (stage_ == Stage::Greeting) {
    allowance_ = kAtOnce;
    const int result = mbedtls_ssl_handshake(&tls_);
    if (mustWait(result)) return LinkState::Opening;
    if (result != 0 || !isRight_) {
      close();
      return LinkState::Closed;
    }
    stage_ = Stage::Open;
  }
  return stage_ == Stage::Open ? LinkState::Open : LinkState::Closed;
}

int Esp32Connection::read(uint8_t* out, size_t capacity) {
  if (stage_ != Stage::Open || capacity == 0) return stage_ == Stage::Open ? 0 : -1;
  int got = 0;
  if (isEncrypted_) {
    allowance_ = kAtOnce;
    got = mbedtls_ssl_read(&tls_, out, capacity);
    if (mustWait(got)) return 0;
  } else {
    got = static_cast<int>(lwip_recv(socket_, out, capacity, MSG_DONTWAIT));
    if (got < 0 && isBusy()) return 0;
  }
  if (got > 0) return got;
  // 0 is the regular end.
  close();
  return -1;
}

int Esp32Connection::write(const uint8_t* bytes, size_t size) {
  if (stage_ != Stage::Open || size == 0) return stage_ == Stage::Open ? 0 : -1;
  int sent = 0;
  if (isEncrypted_) {
    sent = mbedtls_ssl_write(&tls_, bytes, size);
    if (mustWait(sent)) return 0;
  } else {
    sent = static_cast<int>(lwip_send(socket_, bytes, size, MSG_DONTWAIT));
    if (sent < 0 && isBusy()) return 0;
  }
  if (sent > 0) return sent;
  close();
  return -1;
}

void Esp32Connection::close() {
  // One try is enough: the server also notices the end of the TCP connection.
  if (stage_ == Stage::Open && isEncrypted_) mbedtls_ssl_close_notify(&tls_);
  endTls();
  if (socket_ >= 0) lwip_close(socket_);
  socket_ = -1;
  stage_ = Stage::Closed;
}

// --- TLS ---

int Esp32Connection::onSend(void* self, const unsigned char* bytes, size_t size) {
  const int handle = static_cast<Esp32Connection*>(self)->socket_;
  const int sent = static_cast<int>(lwip_send(handle, bytes, size, MSG_DONTWAIT));
  if (sent >= 0) return sent;
  return isBusy() ? MBEDTLS_ERR_SSL_WANT_WRITE : MBEDTLS_ERR_SSL_INTERNAL_ERROR;
}

int Esp32Connection::onReceive(void* self, unsigned char* out, size_t size) {
  Esp32Connection& connection = *static_cast<Esp32Connection*>(self);
  if (connection.allowance_ == 0) return MBEDTLS_ERR_SSL_WANT_READ;
  if (size > connection.allowance_) size = connection.allowance_;
  const int got = static_cast<int>(lwip_recv(connection.socket_, out, size, MSG_DONTWAIT));
  if (got > 0) connection.allowance_ -= static_cast<size_t>(got);
  if (got >= 0) return got;
  return isBusy() ? MBEDTLS_ERR_SSL_WANT_READ : MBEDTLS_ERR_SSL_INTERNAL_ERROR;
}

// mbedTLS calls this for each certificate of the chain during the handshake, before the proof
// that the server has the key to the first one. Only the first one counts, byte for byte.
int Esp32Connection::onCertificate(void* self, mbedtls_x509_crt* certificate, int depth, uint32_t* flags) {
  Esp32Connection& connection = *static_cast<Esp32Connection*>(self);
  if (depth != 0) return 0;
  uint8_t hash[kHashSize];
  const bool isSame = mbedtls_sha256(certificate->raw.p, certificate->raw.len, hash, 0) == 0 &&
                      memcmp(hash, connection.certificate_, kHashSize) == 0;
  connection.isRight_ = isSame;
  if (!isSame) return MBEDTLS_ERR_X509_FATAL_ERROR;
  *flags = 0;
  return 0;
}

bool Esp32Connection::beginTls() {
  mbedtls_ssl_init(&tls_);
  mbedtls_ssl_config_init(&settings_);
  hasTls_ = true;
  if (mbedtls_ssl_config_defaults(&settings_, MBEDTLS_SSL_IS_CLIENT, MBEDTLS_SSL_TRANSPORT_STREAM,
                                  MBEDTLS_SSL_PRESET_DEFAULT) != 0) {
    return false;
  }
  mbedtls_ssl_conf_rng(&settings_, onRandom, nullptr);
  // With 1.2 the comparison always happens inside the handshake, and the contract has it.
  mbedtls_ssl_conf_min_tls_version(&settings_, MBEDTLS_SSL_VERSION_TLS1_2);
  mbedtls_ssl_conf_max_tls_version(&settings_, MBEDTLS_SSL_VERSION_TLS1_2);
  // "Optional" leaves the decision to onCertificate: names, dates and authorities do not count.
  mbedtls_ssl_conf_authmode(&settings_, MBEDTLS_SSL_VERIFY_OPTIONAL);
  mbedtls_ssl_conf_verify(&settings_, onCertificate, this);
  if (mbedtls_ssl_setup(&tls_, &settings_) != 0) return false;
  if (mbedtls_ssl_set_hostname(&tls_, isAddress(host_) ? nullptr : host_) != 0) return false;
  mbedtls_ssl_set_bio(&tls_, this, onSend, onReceive, nullptr);
  return true;
}

void Esp32Connection::endTls() {
  if (!hasTls_) return;
  mbedtls_ssl_free(&tls_);
  mbedtls_ssl_config_free(&settings_);
  hasTls_ = false;
}

}  // namespace otc::chip

#endif
