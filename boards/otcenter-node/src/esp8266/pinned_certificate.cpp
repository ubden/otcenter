#if defined(ESP8266)

#include "pinned_certificate.h"

#include <cstring>

#include <bearssl/bearssl_ssl.h>

namespace otc::chip {

namespace {

void ignoreName(void*, const void*, size_t) {}

}  // namespace

const br_x509_class PinnedCertificate::kClass = {
    sizeof(PinnedCertificate), startChain, startCertificate, append, endCertificate, endChain, key,
};

void PinnedCertificate::begin(const uint8_t sha256[kHashSize]) {
  class_ = &kClass;
  memcpy(wanted_, sha256, kHashSize);
  isFirst_ = true;
  isRight_ = false;
}

PinnedCertificate& PinnedCertificate::self(const br_x509_class* const* context) {
  return *reinterpret_cast<PinnedCertificate*>(const_cast<const br_x509_class**>(context));
}

void PinnedCertificate::startChain(const br_x509_class** context, const char*) {
  PinnedCertificate& me = self(context);
  me.isFirst_ = true;
  me.isRight_ = false;
  br_sha256_init(&me.hash_);
  br_x509_decoder_init(&me.decoder_, ignoreName, nullptr, ignoreName, nullptr);
}

void PinnedCertificate::startCertificate(const br_x509_class**, uint32_t) {}

void PinnedCertificate::append(const br_x509_class** context, const unsigned char* bytes, size_t size) {
  PinnedCertificate& me = self(context);
  if (!me.isFirst_) return;
  br_sha256_update(&me.hash_, bytes, size);
  br_x509_decoder_push(&me.decoder_, bytes, size);
}

void PinnedCertificate::endCertificate(const br_x509_class** context) {
  PinnedCertificate& me = self(context);
  if (!me.isFirst_) return;
  me.isFirst_ = false;
  uint8_t shown[kHashSize];
  br_sha256_out(&me.hash_, shown);
  me.isRight_ = memcmp(shown, me.wanted_, kHashSize) == 0;
}

unsigned PinnedCertificate::endChain(const br_x509_class** context) {
  PinnedCertificate& me = self(context);
  if (me.isFirst_) return BR_ERR_X509_EMPTY_CHAIN;
  if (!me.isRight_) return BR_ERR_X509_NOT_TRUSTED;
  const int error = br_x509_decoder_last_error(&me.decoder_);
  if (error != 0) me.isRight_ = false;
  return static_cast<unsigned>(error);
}

const br_x509_pkey* PinnedCertificate::key(const br_x509_class* const* context, unsigned* usages) {
  PinnedCertificate& me = self(context);
  if (usages) *usages = BR_KEYTYPE_KEYX | BR_KEYTYPE_SIGN;
  return me.isRight_ ? br_x509_decoder_get_pkey(&me.decoder_) : nullptr;
}

}  // namespace otc::chip

#endif
