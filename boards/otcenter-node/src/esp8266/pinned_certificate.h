// The judge that BearSSL asks about the certificate of the server. It accepts exactly one
// certificate, byte for byte, and takes the key out of it. Names, dates and authorities do not
// count.
#pragma once

#include <cstddef>
#include <cstdint>

#include <bearssl/bearssl_hash.h>
#include <bearssl/bearssl_x509.h>

#include "../otc/sizes.h"

namespace otc::chip {

class PinnedCertificate {
 public:
  void begin(const uint8_t sha256[kHashSize]);
  const br_x509_class** judge() { return &class_; }
  bool isRight() const { return isRight_; }

 private:
  static const br_x509_class kClass;

  static PinnedCertificate& self(const br_x509_class* const* context);
  static void startChain(const br_x509_class** context, const char* name);
  static void startCertificate(const br_x509_class** context, uint32_t size);
  static void append(const br_x509_class** context, const unsigned char* bytes, size_t size);
  static void endCertificate(const br_x509_class** context);
  static unsigned endChain(const br_x509_class** context);
  static const br_x509_pkey* key(const br_x509_class* const* context, unsigned* usages);

  const br_x509_class* class_ = nullptr;  // BearSSL finds the object through this first member.
  uint8_t wanted_[kHashSize] = {};
  br_sha256_context hash_;
  br_x509_decoder_context decoder_;
  bool isFirst_ = true;
  bool isRight_ = false;
};

}  // namespace otc::chip
