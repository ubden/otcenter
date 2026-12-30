// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/tools/sdk/lwip2/include/lwip/dns.h
// and ip_addr.h, err.h of the same place
#pragma once

#include <cstdint>

typedef int8_t err_t;
#define ERR_OK 0
#define ERR_MEM -1
#define ERR_INPROGRESS -5
#define ERR_VAL -6
#define ERR_ARG -16

struct ip4_addr {
  uint32_t addr;
};
typedef struct ip4_addr ip4_addr_t;
typedef struct ip_addr {
  union {
    uint32_t ip6[5];
    ip4_addr_t ip4;
  } u_addr;
  uint8_t type;
} ip_addr_t;
#define ip_2_ip4(ipaddr) (&((ipaddr)->u_addr.ip4))

#define LWIP_DNS_ADDRTYPE_IPV4 0
typedef void (*dns_found_callback)(const char* name, const ip_addr_t* ipaddr, void* callback_arg);

extern "C" err_t dns_gethostbyname_addrtype(const char* hostname, ip_addr_t* addr, dns_found_callback found,
                                            void* callback_arg, uint8_t dns_addrtype);
