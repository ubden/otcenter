// SHA-256 and ECDSA P-256 with the cryptography of Windows (CNG), for the tests only.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string>
#include <vector>

class Sha256 {
 public:
  Sha256();
  ~Sha256();
  Sha256(const Sha256&) = delete;
  Sha256& operator=(const Sha256&) = delete;
  void begin();
  void add(const uint8_t* bytes, size_t size);
  void end(uint8_t out[32]);

 private:
  void* algorithm_ = nullptr;
  void* hash_ = nullptr;
};

std::string sha256Hex(const uint8_t* bytes, size_t size);

bool verifyP256(const uint8_t key[65], const uint8_t hash[32], const uint8_t signature[64]);

// A key pair that lives as long as the object.
class SigningKey {
 public:
  SigningKey();
  ~SigningKey();
  SigningKey(const SigningKey&) = delete;
  SigningKey& operator=(const SigningKey&) = delete;
  const uint8_t* publicKey() const { return public_; }
  // In DER form.
  std::vector<uint8_t> sign(const std::string& text) const;

 private:
  void* key_ = nullptr;
  uint8_t public_[65];
};
