// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/tools/sdk/include/bearssl/bearssl_x509.h
#pragma once

#include <cstddef>
#include <cstdint>

#include "bearssl_ec.h"

#define BR_ERR_X509_OK 32
#define BR_ERR_X509_EMPTY_CHAIN 35
#define BR_ERR_X509_TRUNCATED 34
#define BR_ERR_X509_NOT_TRUSTED 62
#define BR_KEYTYPE_KEYX 0x10
#define BR_KEYTYPE_SIGN 0x20

typedef struct {
  unsigned char key_type;
  br_ec_public_key ec;
} br_x509_pkey;

typedef struct br_x509_class_ br_x509_class;
struct br_x509_class_ {
  size_t context_size;
  void (*start_chain)(const br_x509_class** ctx, const char* server_name);
  void (*start_cert)(const br_x509_class** ctx, uint32_t length);
  void (*append)(const br_x509_class** ctx, const unsigned char* buf, size_t len);
  void (*end_cert)(const br_x509_class** ctx);
  unsigned (*end_chain)(const br_x509_class** ctx);
  const br_x509_pkey* (*get_pkey)(const br_x509_class* const* ctx, unsigned* usages);
};

typedef struct {
  br_x509_pkey pkey;
  size_t size;
  unsigned char room[1000];
} br_x509_decoder_context;

extern "C" {
// The version for this chip has two more arguments than the original BearSSL.
void br_x509_decoder_init(br_x509_decoder_context* ctx, void (*append_dn)(void* ctx, const void* buf, size_t len),
                          void* append_dn_ctx, void (*append_in)(void* ctx, const void* buf, size_t len),
                          void* append_in_ctx);
void br_x509_decoder_push(br_x509_decoder_context* ctx, const void* data, size_t len);
br_x509_pkey* br_x509_decoder_get_pkey(br_x509_decoder_context* ctx);
int br_x509_decoder_last_error(br_x509_decoder_context* ctx);
}
