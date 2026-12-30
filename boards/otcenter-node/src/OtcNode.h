// The board as OTCenter sees it. This is the only header that a sketch needs.
//
//   OtcNode node;
//   setup(): node.input(4, "Kapı"); node.joinWifi(name, password); node.begin(config);
//   loop():  node.loop();
//
// Everything else that a node can do stands in otc/node.h.
#pragma once

#if !defined(ESP32) && !defined(ESP8266)
#error "OTCenterNode runs on the ESP32 family and on the ESP8266 only"
#endif

#include "otc/chip.h"
#include "otc/node.h"
#include "otc/rejoin.h"

// One for each program: it owns the watchdog and the free program slot.
class OtcNode : public otc::Node {
 public:
  OtcNode() : otc::Node(otc::chip::board()) {}

  // Joins the network and keeps joining it. Switching on the radio takes up to a second; nobody
  // waits for the network: the program runs on without it.
  // Whoever calls WiFi.begin() instead has to look after the connection as well.
  void joinWifi(const char* name, const char* password);
  bool hasNetwork();
  // Is called from loop() when the connection to the broker comes or goes. isOnline() tells the
  // same at any time.
  void onConnection(void (*function)(bool isOnline)) { onConnection_ = function; }
  // Instead of otc::Node::loop(). The times that stand there hold here too.
  void loop();
  // Also knows the problems that only this chip can have.
  const char* problem() const;

 private:
  void (*onConnection_)(bool) = nullptr;
  bool wasOnline_ = false;
  otc::Rejoin rejoin_;
};
