#if defined(ESP8266)

#include "connection.h"

#include <Arduino.h>

#include <cstring>
#include <new>

#include <bearssl/bearssl_ssl.h>
#include <umm_malloc/umm_heap_select.h>

#include "crypto_stack.h"
#include "pinned_certificate.h"

namespace otc::chip {

namespace {

// What BearSSL adds to a record: 325 bytes on the way in, 85 on the way out.
constexpr size_t kInputExtra = BR_SSL_BUFSIZE_INPUT - 16384;
constexpr size_t kOutputSize = 512 + 85;

// Those of TLS 1.2 with a fresh key for each connection and SHA-256.
constexpr uint16_t kSuites[] = {
    BR_TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256,
    BR_TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256,
    BR_TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256,
    BR_TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256,
};

}  // namespace

struct TlsSession {
  br_ssl_client_context client;
  PinnedCertificate certificate;
  uint8_t output[kOutputSize];
  uint8_t* input = nullptr;
};

void Esp8266Connection::open(const char* host, uint16_t port, const uint8_t* certificate) {
  close();
  isEncrypted_ = certificate != nullptr;
  if (certificate) memcpy(certificate_, certificate, kHashSize);
  isShortOfMemory_ = false;
  isRecordTooLarge_ = false;
  tcp_.open(host, port);
  stage_ = Stage::Connecting;
}

bool Esp8266Connection::beginTls() {
  isShortOfMemory_ = true;
  if (!takeCryptoStack()) return false;
  if (hasMemory(sizeof(TlsSession), sizeof(TlsSession))) tls_ = new (std::nothrow) TlsSession;
  if (!tls_) {
    giveCryptoStack();
    return false;
  }
  const size_t inputSize = largestRecord_ + kInputExtra;
#if defined(UMM_HEAP_IRAM)
  {
    // The "2nd heap" of the menu. Wi-Fi does not use it, so nothing has to stay free there.
    HeapSelectIram inSecondHeap;
    if (hasBlock(inputSize)) tls_->input = new (std::nothrow) uint8_t[inputSize];
  }
#endif
  if (!tls_->input && hasMemory(inputSize, inputSize)) tls_->input = new (std::nothrow) uint8_t[inputSize];
  if (!tls_->input) return false;
  isShortOfMemory_ = false;

  br_ssl_client_context* client = &tls_->client;
  br_ssl_engine_context* engine = &client->eng;
  br_ssl_client_zero(client);
  br_ssl_engine_add_flags(engine, BR_OPT_NO_RENEGOTIATION);
  br_ssl_engine_set_versions(engine, BR_TLS12, BR_TLS12);
  br_ssl_engine_set_suites(engine, kSuites, sizeof kSuites / sizeof kSuites[0]);
  br_ssl_engine_set_default_rsavrfy(engine);
  br_ssl_engine_set_default_ecdsa(engine);
  br_ssl_engine_set_hash(engine, br_sha256_ID, &br_sha256_vtable);
  br_ssl_engine_set_prf_sha256(engine, &br_tls12_sha256_prf);
  br_ssl_engine_set_default_aes_gcm(engine);
  br_ssl_engine_set_default_chapol(engine);
  tls_->certificate.begin(certificate_);
  br_ssl_engine_set_x509(engine, tls_->certificate.judge());
  br_ssl_engine_set_buffers_bidi(engine, tls_->input, inputSize, tls_->output, sizeof tls_->output);
  uint8_t chance[32];
  ESP.random(chance, sizeof chance);
  br_ssl_engine_inject_entropy(engine, chance, sizeof chance);
  const char* name = isAddress(tcp_.host()) ? nullptr : tcp_.host();
  bool isReady = false;
  auto reset = [&] { isReady = br_ssl_client_reset(client, name, 0) == 1; };
  onCryptoStack(reset);
  return isReady;
}

void Esp8266Connection::endTls() {
  if (!tls_) return;
  delete[] tls_->input;
  delete tls_;
  tls_ = nullptr;
  giveCryptoStack();
}

bool Esp8266Connection::pump() {
  br_ssl_engine_context* engine = &tls_->client.eng;
  for (;;) {
    const unsigned state = br_ssl_engine_current_state(engine);
    if (state == BR_SSL_CLOSED) {
      if (br_ssl_engine_last_error(engine) == BR_ERR_TOO_LARGE) isRecordTooLarge_ = true;
      return false;
    }
    size_t size = 0;
    if (state & BR_SSL_SENDREC) {
      const unsigned char* bytes = br_ssl_engine_sendrec_buf(engine, &size);
      size = tcp_.write(bytes, size);
      if (size > 0) {
        auto confirm = [&] { br_ssl_engine_sendrec_ack(engine, size); };
        onCryptoStack(confirm);
        continue;
      }
    }
    if (state & BR_SSL_RECVREC) {
      unsigned char* room = br_ssl_engine_recvrec_buf(engine, &size);
      size = tcp_.read(room, size);
      if (size > 0) {
        auto confirm = [&] { br_ssl_engine_recvrec_ack(engine, size); };
        onCryptoStack(confirm);
        continue;
      }
    }
    // The network has nothing more, but BearSSL may still hold bytes for the program.
    return tcp_.state() == Tcp::State::Open || (state & BR_SSL_RECVAPP) != 0;
  }
}

LinkState Esp8266Connection::state() {
  if (stage_ == Stage::Connecting) {
    const Tcp::State state = tcp_.state();
    if (state == Tcp::State::Opening) return LinkState::Opening;
    if (state == Tcp::State::Closed || (isEncrypted_ && !beginTls())) {
      close();
      return LinkState::Closed;
    }
    stage_ = isEncrypted_ ? Stage::Greeting : Stage::Open;
  }
  if (stage_ == Stage::Greeting) {
    if (!pump()) {
      close();
      return LinkState::Closed;
    }
    // BearSSL only takes bytes of the program when the handshake is over.
    const bool isDone = br_ssl_engine_current_state(&tls_->client.eng) & BR_SSL_SENDAPP;
    if (!isDone) return LinkState::Opening;
    if (!tls_->certificate.isRight()) {
      close();
      return LinkState::Closed;
    }
    stage_ = Stage::Open;
  }
  return stage_ == Stage::Open ? LinkState::Open : LinkState::Closed;
}

int Esp8266Connection::read(uint8_t* out, size_t capacity) {
  if (stage_ != Stage::Open) return -1;
  if (!isEncrypted_) {
    const size_t size = tcp_.read(out, capacity);
    if (size > 0) return static_cast<int>(size);
    if (tcp_.state() == Tcp::State::Open) return 0;
    close();
    return -1;
  }
  if (!pump()) {
    close();
    return -1;
  }
  br_ssl_engine_context* engine = &tls_->client.eng;
  if (!(br_ssl_engine_current_state(engine) & BR_SSL_RECVAPP)) return 0;
  size_t size = 0;
  const unsigned char* bytes = br_ssl_engine_recvapp_buf(engine, &size);
  if (size > capacity) size = capacity;
  memcpy(out, bytes, size);
  auto confirm = [&] { br_ssl_engine_recvapp_ack(engine, size); };
  onCryptoStack(confirm);
  return static_cast<int>(size);
}

int Esp8266Connection::write(const uint8_t* bytes, size_t size) {
  if (stage_ != Stage::Open) return -1;
  if (!isEncrypted_) {
    const size_t taken = tcp_.write(bytes, size);
    if (taken > 0 || tcp_.state() == Tcp::State::Open) return static_cast<int>(taken);
    close();
    return -1;
  }
  if (!pump()) {
    close();
    return -1;
  }
  br_ssl_engine_context* engine = &tls_->client.eng;
  if (!(br_ssl_engine_current_state(engine) & BR_SSL_SENDAPP)) return 0;
  size_t room = 0;
  unsigned char* place = br_ssl_engine_sendapp_buf(engine, &room);
  if (size > room) size = room;
  memcpy(place, bytes, size);
  auto send = [&] {
    br_ssl_engine_sendapp_ack(engine, size);
    br_ssl_engine_flush(engine, 0);
  };
  if (size > 0) onCryptoStack(send);
  // What does not fit into the TCP buffer now goes out with the next call.
  pump();
  return static_cast<int>(size);
}

void Esp8266Connection::close() {
  if (stage_ == Stage::Open && tls_) {
    br_ssl_engine_context* engine = &tls_->client.eng;
    auto end = [&] { br_ssl_engine_close(engine); };
    onCryptoStack(end);
    pump();
  }
  endTls();
  tcp_.close();
  stage_ = Stage::Closed;
}

}  // namespace otc::chip

#endif
