// What a chip family brings: src/esp32 and src/esp8266 each fill this in.
#pragma once

#include <cstdint>

#include "board.h"

namespace otc::chip {

// The one board that the program runs on.
Board& board();

// Joins a Wi-Fi network as a station, without waiting for it and without storing the password in the
// flash: the program file already contains it. Both texts are only used during the call.
void joinWifi(const char* name, const char* password);
// Tells the station to try again with the same network. Does not wait.
void rejoinWifi();

// What is wrong at present and only this chip can know, in English; empty when all is well.
const char* problem();
// Something that stays as it is and only limits what the board can do, for example a pin.
const char* hint();

}  // namespace otc::chip
