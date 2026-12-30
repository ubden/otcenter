// Stand-in for https://github.com/Mbed-TLS/mbedtls/blob/v3.6.4/include/mbedtls/x509_crt.h, x509.h and asn1.h
#pragma once

#include <cstddef>

#define MBEDTLS_ERR_X509_FATAL_ERROR -0x3000

typedef struct mbedtls_asn1_buf {
  int tag;
  size_t len;
  unsigned char* p;
} mbedtls_asn1_buf;
typedef mbedtls_asn1_buf mbedtls_x509_buf;
typedef struct mbedtls_x509_crt {
  int own_buffer;
  mbedtls_x509_buf raw;
} mbedtls_x509_crt;
