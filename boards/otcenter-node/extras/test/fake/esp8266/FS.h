// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/cores/esp8266/FS.h
#pragma once

#include <cstddef>
#include <cstdint>
#include <string>

class File {
 public:
  File() {}
  File(const char* path, bool isWriting);
  size_t write(const uint8_t* buf, size_t size);
  int read();
  int read(uint8_t* buf, size_t size);
  size_t size() const;
  void close();
  operator bool() const { return isOpen_; }

 private:
  std::string path_;
  std::string content_;
  size_t at_ = 0;
  bool isOpen_ = false;
  bool isWriting_ = false;
};

class FSConfig {
 public:
  explicit FSConfig(uint32_t type, bool autoFormat) : _type(type), _autoFormat(autoFormat) {}
  uint32_t _type;
  bool _autoFormat;
};

class FS {
 public:
  bool setConfig(const FSConfig& cfg);
  bool begin();
  bool format();
  File open(const char* path, const char* mode);
  bool exists(const char* path);
};
