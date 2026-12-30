#if defined(ESP32) || defined(ESP8266)

#include "name_query.h"

#if defined(ESP32)
#include <esp_netif.h>
#endif

namespace otc::chip {

void NameQuery::finish(const ip_addr_t* address) {
  if (address) address_ = ip_2_ip4(address)->addr;
  state_.store(address && address_ != 0 ? State::Found : State::Failed);
}

void NameQuery::onAnswer(const char*, const ip_addr_t* address, void* self) {
  static_cast<NameQuery*>(self)->finish(address);
}

int NameQuery::askNow(void* self) {
  NameQuery& query = *static_cast<NameQuery*>(self);
  ip_addr_t found = {};
  const err_t result = dns_gethostbyname_addrtype(query.host_, &found, onAnswer, self, LWIP_DNS_ADDRTYPE_IPV4);
  if (result == ERR_OK) query.finish(&found);
  // Without a server for names, or with a name that is too long.
  if (result != ERR_OK && result != ERR_INPROGRESS) query.finish(nullptr);
  return 0;
}

bool NameQuery::ask(const char* host) {
  if (state_.load() == State::Asking) return false;
  host_ = host;
  address_ = 0;
  state_.store(State::Asking);
#if defined(ESP32)
  // lwIP may only be called from its own task. This waits for that task, not for the network.
  if (esp_netif_tcpip_exec(askNow, this) != ESP_OK) finish(nullptr);
#else
  askNow(this);
#endif
  return true;
}

}  // namespace otc::chip

#endif
