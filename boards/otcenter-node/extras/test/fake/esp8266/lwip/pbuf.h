// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/tools/sdk/lwip2/include/lwip/pbuf.h
#pragma once

#include <cstdint>

struct pbuf {
  struct pbuf* next;
  void* payload;
  uint16_t tot_len;
  uint16_t len;
  uint8_t type_internal;
  uint8_t flags;
  uint8_t ref;
  uint8_t if_idx;
};

extern "C" {
uint8_t pbuf_free(struct pbuf* p);
void pbuf_cat(struct pbuf* head, struct pbuf* tail);
void pbuf_ref(struct pbuf* p);
}
