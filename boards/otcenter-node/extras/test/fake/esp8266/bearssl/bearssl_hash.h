// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/tools/sdk/include/bearssl/bearssl_hash.h
#pragma once

#include <cstddef>
#include <cstdint>

typedef struct br_hash_class_ br_hash_class;
struct br_hash_class_ {
  size_t context_size;
};
typedef struct {
  const br_hash_class* vtable;
  unsigned char buf[64];
  uint64_t count;
  uint32_t val[8];
} br_sha256_context;

#define br_sha256_ID 4

extern "C" {
extern const br_hash_class br_sha256_vtable;
void br_sha256_init(br_sha256_context* ctx);
void br_sha256_update(br_sha256_context* ctx, const void* data, size_t len);
void br_sha256_out(const br_sha256_context* ctx, void* out);
}
