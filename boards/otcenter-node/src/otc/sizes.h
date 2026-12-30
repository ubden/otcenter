// Limits of the contract docs/protokol/otc-dugumu.md and sizes of the fixed buffers.
#pragma once

#include <cstddef>
#include <cstdint>

// Largest text of one message. The contract allows 8 KB. A chip with little memory may set
// less, but not below 3 KB: the longest cmd/load that OTCenter writes needs about 2.5 KB.
#ifndef OTC_MESSAGE_LIMIT
#if defined(ESP8266)
#define OTC_MESSAGE_LIMIT 3072
#else
#define OTC_MESSAGE_LIMIT 8192
#endif
#endif

namespace otc {

constexpr const char* kLibraryVersion = "0.1.0";

constexpr size_t kMessageLimit = OTC_MESSAGE_LIMIT;
static_assert(kMessageLimit >= 3072 && kMessageLimit <= 8192, "OTC_MESSAGE_LIMIT is out of range");

#if defined(ESP8266)
constexpr size_t kMaxPins = 32;  // It has 17 of its own; the memory is worth more.
#else
constexpr size_t kMaxPins = 64;
#endif
constexpr size_t kMaxName = 32;
constexpr size_t kMaxId = 32;
constexpr size_t kMaxUrl = 256;

constexpr size_t kHashSize = 32;
constexpr size_t kSignatureSize = 64;
constexpr size_t kKeySize = 65;

}  // namespace otc
