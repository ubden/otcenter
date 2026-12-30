// TCP and TLS on the ESP32 family: lwIP sockets and mbedTLS 3, none of which ever waits.
#pragma once

#include <mbedtls/ssl.h>

#include "../chip/name_query.h"
#include "../otc/connection.h"

namespace otc::chip {

// An object must live as long as the program, because of NameQuery.
class Esp32Connection final : public Connection {
 public:
  void open(const char* host, uint16_t port, const uint8_t* certificate) override;
  LinkState state() override;
  int read(uint8_t* out, size_t capacity) override;
  int write(const uint8_t* bytes, size_t size) override;
  void close() override;

 private:
  enum class Stage : uint8_t { Closed, Naming, Connecting, Greeting, Open };

  bool beginTcp();
  int isConnected();
  bool beginTls();
  void endTls();

  static int onSend(void* self, const unsigned char* bytes, size_t size);
  static int onReceive(void* self, unsigned char* out, size_t size);
  static int onCertificate(void* self, mbedtls_x509_crt* certificate, int depth, uint32_t* flags);

  NameQuery query_;
  char host_[128] = "";
  uint16_t port_ = 0;
  uint8_t certificate_[kHashSize] = {};
  bool isEncrypted_ = false;
  bool isAsked_ = false;
  bool isRight_ = false;  // The server has shown the certificate that was demanded.
  bool hasTls_ = false;
  Stage stage_ = Stage::Closed;
  int socket_ = -1;
  size_t allowance_ = 0;  // Bytes that mbedTLS may still fetch in this call.
  mbedtls_ssl_context tls_;
  mbedtls_ssl_config settings_;
};

}  // namespace otc::chip
