#include "windows_crypto.h"

#include <windows.h>

#include <bcrypt.h>

#include <cstdlib>
#include <cstring>

namespace {

void must(NTSTATUS status) {
  if (status < 0) abort();
}

BCRYPT_ALG_HANDLE curve() {
  static BCRYPT_ALG_HANDLE algorithm = [] {
    BCRYPT_ALG_HANDLE handle = nullptr;
    must(BCryptOpenAlgorithmProvider(&handle, BCRYPT_ECDSA_P256_ALGORITHM, nullptr, 0));
    return handle;
  }();
  return algorithm;
}

struct KeyBlob {
  BCRYPT_ECCKEY_BLOB head;
  uint8_t point[64];
};

void putDerNumber(std::vector<uint8_t>& out, const uint8_t* number) {
  size_t size = 32;
  while (size > 1 && *number == 0) {
    ++number;
    --size;
  }
  const bool needsZero = *number & 0x80;
  out.push_back(2);
  out.push_back(static_cast<uint8_t>(size + (needsZero ? 1 : 0)));
  if (needsZero) out.push_back(0);
  out.insert(out.end(), number, number + size);
}

}  // namespace

Sha256::Sha256() { must(BCryptOpenAlgorithmProvider(&algorithm_, BCRYPT_SHA256_ALGORITHM, nullptr, 0)); }

Sha256::~Sha256() {
  if (hash_) BCryptDestroyHash(hash_);
  BCryptCloseAlgorithmProvider(algorithm_, 0);
}

void Sha256::begin() {
  if (hash_) BCryptDestroyHash(hash_);
  must(BCryptCreateHash(algorithm_, &hash_, nullptr, 0, nullptr, 0, 0));
}

void Sha256::add(const uint8_t* bytes, size_t size) {
  must(BCryptHashData(hash_, const_cast<uint8_t*>(bytes), static_cast<ULONG>(size), 0));
}

void Sha256::end(uint8_t out[32]) {
  must(BCryptFinishHash(hash_, out, 32, 0));
  BCryptDestroyHash(hash_);
  hash_ = nullptr;
}

std::string sha256Hex(const uint8_t* bytes, size_t size) {
  uint8_t hash[32];
  Sha256 sha;
  sha.begin();
  sha.add(bytes, size);
  sha.end(hash);
  std::string text;
  for (uint8_t byte : hash) {
    text += "0123456789abcdef"[byte >> 4];
    text += "0123456789abcdef"[byte & 15];
  }
  return text;
}

bool verifyP256(const uint8_t key[65], const uint8_t hash[32], const uint8_t signature[64]) {
  if (key[0] != 4) return false;
  KeyBlob blob;
  blob.head = {BCRYPT_ECDSA_PUBLIC_P256_MAGIC, 32};
  memcpy(blob.point, key + 1, 64);
  BCRYPT_KEY_HANDLE handle = nullptr;
  if (BCryptImportKeyPair(curve(), nullptr, BCRYPT_ECCPUBLIC_BLOB, &handle,
                          reinterpret_cast<uint8_t*>(&blob), sizeof blob, 0) < 0) {
    return false;
  }
  const NTSTATUS status = BCryptVerifySignature(handle, nullptr, const_cast<uint8_t*>(hash), 32,
                                                const_cast<uint8_t*>(signature), 64, 0);
  BCryptDestroyKey(handle);
  return status == 0;
}

SigningKey::SigningKey() {
  must(BCryptGenerateKeyPair(curve(), &key_, 256, 0));
  must(BCryptFinalizeKeyPair(key_, 0));
  KeyBlob blob;
  ULONG size = 0;
  must(BCryptExportKey(key_, nullptr, BCRYPT_ECCPUBLIC_BLOB, reinterpret_cast<uint8_t*>(&blob),
                       sizeof blob, &size, 0));
  public_[0] = 4;
  memcpy(public_ + 1, blob.point, 64);
}

SigningKey::~SigningKey() { BCryptDestroyKey(key_); }

std::vector<uint8_t> SigningKey::sign(const std::string& text) const {
  uint8_t hash[32];
  Sha256 sha;
  sha.begin();
  sha.add(reinterpret_cast<const uint8_t*>(text.data()), text.size());
  sha.end(hash);
  uint8_t plain[64];
  ULONG size = 0;
  must(BCryptSignHash(key_, nullptr, hash, 32, plain, 64, &size, 0));
  std::vector<uint8_t> numbers;
  putDerNumber(numbers, plain);
  putDerNumber(numbers, plain + 32);
  std::vector<uint8_t> der = {0x30, static_cast<uint8_t>(numbers.size())};
  der.insert(der.end(), numbers.begin(), numbers.end());
  return der;
}
