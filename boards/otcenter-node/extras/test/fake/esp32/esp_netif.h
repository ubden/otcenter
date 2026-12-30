// Stand-in for https://github.com/espressif/esp-idf/blob/v5.5/components/esp_netif/include/esp_netif.h, esp_netif_types.h and esp_netif_ip_addr.h
#pragma once

#include "esp_err.h"

struct esp_ip4_addr {
  uint32_t addr;
};
typedef struct esp_ip4_addr esp_ip4_addr_t;
typedef struct {
  esp_ip4_addr_t ip;
  esp_ip4_addr_t netmask;
  esp_ip4_addr_t gw;
} esp_netif_ip_info_t;
typedef struct esp_netif_obj esp_netif_t;
typedef esp_err_t (*esp_netif_callback_fn)(void* ctx);

extern "C" {
esp_netif_t* esp_netif_get_default_netif(void);
esp_err_t esp_netif_get_ip_info(esp_netif_t* esp_netif, esp_netif_ip_info_t* ip_info);
bool esp_netif_is_netif_up(esp_netif_t* esp_netif);
esp_err_t esp_netif_tcpip_exec(esp_netif_callback_fn fn, void* ctx);
}
