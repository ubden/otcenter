#if defined(ESP8266)

#include "tcp.h"

#include <ESP8266WiFi.h>

#include <cstring>

#include "../otc/text.h"

namespace otc::chip {

void Tcp::open(const char* host, uint16_t port) {
  close();
  if (strlen(host) >= sizeof host_) return;
  copyText(host_, sizeof host_, host);
  port_ = port;
  isAsked_ = false;
  isNaming_ = true;
}

Tcp::State Tcp::state() {
  if (isNaming_) {
    if (!isAsked_) isAsked_ = query_.ask(host_);
    if (!isAsked_ || query_.state() == NameQuery::State::Asking) return State::Opening;
    isNaming_ = false;
    if (query_.state() != NameQuery::State::Found || !connect()) close();
  }
  if (received_) return State::Open;
  if (!pcb_ || isEnded_) return State::Closed;
  return isConnected_ ? State::Open : State::Opening;
}

bool Tcp::connect() {
  pcb_ = tcp_new();
  if (!pcb_) return false;
  tcp_arg(pcb_, this);
  tcp_recv(pcb_, onReceived);
  tcp_err(pcb_, onError);
  tcp_nagle_disable(pcb_);
  ip_addr_t address = {};
  ip_2_ip4(&address)->addr = query_.address();
  return tcp_connect(pcb_, &address, port_, onConnected) == ERR_OK;
}

err_t Tcp::onConnected(void* self, tcp_pcb*, err_t) {
  static_cast<Tcp*>(self)->isConnected_ = true;
  return ERR_OK;
}

err_t Tcp::onReceived(void* self, tcp_pcb*, pbuf* bytes, err_t) {
  Tcp& tcp = *static_cast<Tcp*>(self);
  if (!bytes) {
    tcp.isEnded_ = true;
  } else if (tcp.received_) {
    pbuf_cat(tcp.received_, bytes);
  } else {
    tcp.received_ = bytes;
    tcp.taken_ = 0;
  }
  return ERR_OK;
}

// lwIP has already given the connection free.
void Tcp::onError(void* self, err_t) { static_cast<Tcp*>(self)->pcb_ = nullptr; }

size_t Tcp::read(uint8_t* out, size_t capacity) {
  size_t size = 0;
  while (received_ && size < capacity) {
    const size_t left = received_->len - taken_;
    const size_t here = left < capacity - size ? left : capacity - size;
    memcpy(out + size, static_cast<const uint8_t*>(received_->payload) + taken_, here);
    size += here;
    taken_ += here;
    if (taken_ < received_->len) break;
    pbuf* rest = received_->next;
    if (rest) pbuf_ref(rest);
    pbuf_free(received_);
    received_ = rest;
    taken_ = 0;
  }
  // Opens the window for as much again.
  if (pcb_ && size > 0) tcp_recved(pcb_, static_cast<uint16_t>(size));
  return size;
}

size_t Tcp::write(const uint8_t* bytes, size_t size) {
  if (!pcb_ || !isConnected_) return 0;
  const size_t room = tcp_sndbuf(pcb_);
  if (size > room) size = room;
  if (size == 0) return 0;
  const err_t result = tcp_write(pcb_, bytes, static_cast<uint16_t>(size), TCP_WRITE_FLAG_COPY);
  tcp_output(pcb_);
  return result == ERR_OK ? size : 0;
}

void Tcp::letGo() {
  tcp_arg(pcb_, nullptr);
  tcp_recv(pcb_, nullptr);
  tcp_err(pcb_, nullptr);
}

void Tcp::close() {
  isNaming_ = false;
  if (received_) pbuf_free(received_);
  received_ = nullptr;
  taken_ = 0;
  if (pcb_) {
    letGo();
    // Sends what is still in the buffer. Without memory for that it ends at once. So it does
    // without Wi-Fi: lwIP would keep the bytes and try for minutes, once for each lost connection.
    if (!WiFi.isConnected() || tcp_close(pcb_) != ERR_OK) tcp_abort(pcb_);
  }
  pcb_ = nullptr;
  isConnected_ = false;
  isEnded_ = false;
}

}  // namespace otc::chip

#endif
