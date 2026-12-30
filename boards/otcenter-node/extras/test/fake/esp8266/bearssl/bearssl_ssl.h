// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/tools/sdk/include/bearssl/bearssl_ssl.h
// The engine behind it (chip.cpp) speaks a toy language, not TLS.
#pragma once

#include <cstddef>
#include <cstdint>

#include "bearssl_hash.h"
#include "bearssl_x509.h"

#define BR_SSL_BUFSIZE_INPUT (16384 + 325)
#define BR_TLS12 0x0303
#define BR_OPT_NO_RENEGOTIATION ((uint32_t)1 << 1)
#define BR_ERR_TOO_LARGE 6
#define BR_SSL_CLOSED 0x0001
#define BR_SSL_SENDREC 0x0002
#define BR_SSL_RECVREC 0x0004
#define BR_SSL_SENDAPP 0x0008
#define BR_SSL_RECVAPP 0x0010
#define BR_TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256 0xC02B
#define BR_TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256 0xC02F
#define BR_TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256 0xCCA8
#define BR_TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256 0xCCA9

typedef void (*br_tls_prf_impl)(void* dst, size_t len, const void* secret, size_t secret_len);

typedef struct {
  const br_x509_class** x509ctx;
  unsigned char* input;
  size_t inputSize;
  unsigned char* output;
  size_t outputSize;
  size_t inputFill;
  size_t outputFill;
  size_t taken;      // Bytes of the present record that the program has read.
  size_t pending;    // Bytes of the program that wait for a flush.
  bool isDone;
  bool isClosed;
  int error;
  bool isSeeded;
  unsigned versions;
  unsigned parts;    // Which of the needed parts were set.
} br_ssl_engine_context;
typedef struct {
  br_ssl_engine_context eng;
} br_ssl_client_context;

extern "C" {
void br_tls12_sha256_prf(void* dst, size_t len, const void* secret, size_t secret_len);
void br_ssl_client_zero(br_ssl_client_context* cc);
int br_ssl_client_reset(br_ssl_client_context* cc, const char* server_name, int resume_session);
void br_ssl_engine_set_suites(br_ssl_engine_context* cc, const uint16_t* suites, size_t suites_num);
void br_ssl_engine_set_default_rsavrfy(br_ssl_engine_context* cc);
void br_ssl_engine_set_default_ecdsa(br_ssl_engine_context* cc);
void br_ssl_engine_set_default_aes_gcm(br_ssl_engine_context* cc);
void br_ssl_engine_set_default_chapol(br_ssl_engine_context* cc);
void br_ssl_engine_set_buffers_bidi(br_ssl_engine_context* cc, void* ibuf, size_t ibuf_len, void* obuf,
                                    size_t obuf_len);
void br_ssl_engine_inject_entropy(br_ssl_engine_context* cc, const void* data, size_t len);
unsigned br_ssl_engine_current_state(const br_ssl_engine_context* cc);
unsigned char* br_ssl_engine_sendapp_buf(const br_ssl_engine_context* cc, size_t* len);
void br_ssl_engine_sendapp_ack(br_ssl_engine_context* cc, size_t len);
unsigned char* br_ssl_engine_recvapp_buf(const br_ssl_engine_context* cc, size_t* len);
void br_ssl_engine_recvapp_ack(br_ssl_engine_context* cc, size_t len);
unsigned char* br_ssl_engine_sendrec_buf(const br_ssl_engine_context* cc, size_t* len);
void br_ssl_engine_sendrec_ack(br_ssl_engine_context* cc, size_t len);
unsigned char* br_ssl_engine_recvrec_buf(const br_ssl_engine_context* cc, size_t* len);
void br_ssl_engine_recvrec_ack(br_ssl_engine_context* cc, size_t len);
void br_ssl_engine_flush(br_ssl_engine_context* cc, int force);
void br_ssl_engine_close(br_ssl_engine_context* cc);
}

// Inline functions in the real header, too.
static inline int br_ssl_engine_last_error(const br_ssl_engine_context* cc) { return cc->error; }
static inline void br_ssl_engine_add_flags(br_ssl_engine_context*, uint32_t) {}
static inline void br_ssl_engine_set_versions(br_ssl_engine_context* cc, unsigned version_min, unsigned version_max) {
  cc->versions = version_min << 16 | version_max;
}
static inline void br_ssl_engine_set_hash(br_ssl_engine_context* cc, int id, const br_hash_class*) {
  cc->parts |= id == br_sha256_ID ? 1u : 0u;
}
static inline void br_ssl_engine_set_prf_sha256(br_ssl_engine_context* cc, br_tls_prf_impl) { cc->parts |= 2; }
static inline void br_ssl_engine_set_x509(br_ssl_engine_context* cc, const br_x509_class** x509ctx) {
  cc->x509ctx = x509ctx;
}
