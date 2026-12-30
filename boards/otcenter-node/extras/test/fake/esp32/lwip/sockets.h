// Stand-in for https://github.com/espressif/esp-lwip/blob/2.2.0-esp/src/include/lwip/sockets.h
#pragma once

#include <cstddef>
#include <cstdint>

typedef uint32_t socklen_t;
typedef ptrdiff_t ssize_t;
struct in_addr {
  uint32_t s_addr;
};
struct sockaddr {
  uint8_t sa_len;
  uint8_t sa_family;
  char sa_data[14];
};
struct sockaddr_in {
  uint8_t sin_len;
  uint8_t sin_family;
  uint16_t sin_port;
  struct in_addr sin_addr;
  char sin_zero[8];
};
struct timeval {
  long tv_sec;
  long tv_usec;
};
typedef struct {
  uint32_t bits[2];
} fd_set;
#define FD_ZERO(set) (*(set) = fd_set())
#define FD_SET(n, set) ((set)->bits[(n) / 32] |= 1u << ((n) % 32))

#define AF_INET 2
#define SOCK_STREAM 1
#define IPPROTO_TCP 6
#define SOL_SOCKET 0xfff
#define SO_ERROR 0x1007
#define TCP_NODELAY 0x01
#define MSG_DONTWAIT 0x08
#define F_SETFL 4
#define O_NONBLOCK 0x4000
#define htons(x) ((uint16_t)((((x)&0xff) << 8) | (((x) >> 8) & 0xff)))

extern "C" {
int lwip_socket(int domain, int type, int protocol);
int lwip_connect(int s, const struct sockaddr* name, socklen_t namelen);
int lwip_fcntl(int s, int cmd, int val);
int lwip_setsockopt(int s, int level, int optname, const void* optval, socklen_t optlen);
int lwip_getsockopt(int s, int level, int optname, void* optval, socklen_t* optlen);
int lwip_select(int maxfdp1, fd_set* readset, fd_set* writeset, fd_set* exceptset, struct timeval* timeout);
ssize_t lwip_send(int s, const void* dataptr, size_t size, int flags);
ssize_t lwip_recv(int s, void* mem, size_t len, int flags);
int lwip_close(int s);
}
