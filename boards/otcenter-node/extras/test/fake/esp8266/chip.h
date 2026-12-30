// The controls of the ESP8266 in memory, for the tests of src/esp8266.
#pragma once

#include <map>
#include <string>
#include <vector>

#include "../server.h"

struct FakeEsp8266 {
  uint32_t tick = 1000;
  FakeServer server;
  bool hasAddress = true;
  bool isAnswerLate = false;
  size_t pieceSize = 100;       // Of the received pbufs.
  uint16_t sendRoom = 2000;
  int aborts = 0;               // Connections that were given up without a goodbye.

  uint32_t heap = 40000;
  uint32_t stackUsers = 0;
  bool hasAborted = false;      // The core gave up: no memory for the second stack.
  int reason = 4;

  std::map<std::string, std::string> files;
  uint32_t filesSize = 0x100000;
  bool isFormatted = true;
  bool isAreaEmpty = false;
  bool losesWrites = false;
  int formats = 0;

  uint32_t updateSize = 0;
  std::string update;
  bool isUpdateRight = true;
  int copies = 0;               // How often the bootloader was told to take the new program.
  int restarts = 0;

  std::map<int, int> levels;
  std::vector<std::string> wifi;
  void (*everySecond)() = nullptr;
};

extern FakeEsp8266 chip;
void answerNames();
// What the network does between two turns of the program.
void network();
// The server ends the connection without a word.
void breakConnection();
int openPbufs();
