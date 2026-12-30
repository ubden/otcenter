#if defined(ESP8266)

#include "crypto_stack.h"

#include <StackThunk.h>

#include <cstdlib>

extern "C" {
void otc_run(void (*work)(void*), void* argument) { work(argument); }
void thunk_otc_run(void (*work)(void*), void* argument);
make_stack_thunk(otc_run);
}

namespace otc::chip {

namespace {

// As in StackThunk.cpp of the core, and what the heap needs around it.
constexpr uint32_t kStackSize = 6200 + 16;

}  // namespace

bool hasBlock(size_t size) {
#if defined(UMM_INFO)
  return ESP.getMaxFreeBlockSize() >= size;
#else
  void* block = malloc(size);
  free(block);
  return block != nullptr;
#endif
}

bool hasMemory(size_t size, size_t largest) {
  return ESP.getFreeHeap() >= size + kReserve && hasBlock(largest);
}

bool takeCryptoStack() {
  if (stack_thunk_get_refcnt() == 0 && !hasMemory(kStackSize, kStackSize)) return false;
  stack_thunk_add_ref();
  return true;
}

void giveCryptoStack() { stack_thunk_del_ref(); }

void runOnCryptoStack(void (*work)(void*), void* argument) {
  // One step of a handshake can take more than a second.
  ESP.wdtFeed();
  thunk_otc_run(work, argument);
  ESP.wdtFeed();
}

}  // namespace otc::chip

#endif
