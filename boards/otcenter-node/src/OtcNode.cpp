#include "OtcNode.h"

void OtcNode::joinWifi(const char* name, const char* password) {
  otc::chip::joinWifi(name, password);
  rejoin_.start(otc::chip::board().milliseconds());
}

bool OtcNode::hasNetwork() { return otc::chip::board().hasNetwork(); }

void OtcNode::loop() {
  otc::Board& board = otc::chip::board();
  if (rejoin_.isDue(board.milliseconds(), board.hasNetwork())) otc::chip::rejoinWifi();
  otc::Node::loop();
  if (isOnline() == wasOnline_) return;
  wasOnline_ = isOnline();
  if (onConnection_) onConnection_(wasOnline_);
}

const char* OtcNode::problem() const {
  const char* ofChip = otc::chip::problem();
  if (ofChip[0]) return ofChip;
  const char* ofNode = otc::Node::problem();
  return ofNode[0] ? ofNode : otc::chip::hint();
}
