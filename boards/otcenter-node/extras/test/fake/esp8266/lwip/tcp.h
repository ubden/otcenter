// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/tools/sdk/lwip2/include/lwip/tcp.h
#pragma once

#include "dns.h"
#include "pbuf.h"

struct tcp_pcb {
  uint16_t snd_buf;
};
typedef err_t (*tcp_connected_fn)(void* arg, struct tcp_pcb* tpcb, err_t err);
typedef err_t (*tcp_recv_fn)(void* arg, struct tcp_pcb* tpcb, struct pbuf* p, err_t err);
typedef void (*tcp_err_fn)(void* arg, err_t err);

#define TCP_WRITE_FLAG_COPY 0x01
#define tcp_sndbuf(pcb) ((pcb)->snd_buf)
#define tcp_nagle_disable(pcb) ((void)(pcb))

extern "C" {
struct tcp_pcb* tcp_new(void);
void tcp_arg(struct tcp_pcb* pcb, void* arg);
void tcp_recv(struct tcp_pcb* pcb, tcp_recv_fn recv);
void tcp_err(struct tcp_pcb* pcb, tcp_err_fn err);
void tcp_recved(struct tcp_pcb* pcb, uint16_t len);
err_t tcp_connect(struct tcp_pcb* pcb, const ip_addr_t* ipaddr, uint16_t port, tcp_connected_fn connected);
err_t tcp_write(struct tcp_pcb* pcb, const void* dataptr, uint16_t len, uint8_t apiflags);
err_t tcp_output(struct tcp_pcb* pcb);
err_t tcp_close(struct tcp_pcb* pcb);
void tcp_abort(struct tcp_pcb* pcb);
}
