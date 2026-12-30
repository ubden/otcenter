// Writes JSON into a buffer of fixed size.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

namespace otc {

// What does not fit is not written, but counted: size() tells how much room is needed.
// Field names must be plain ASCII.
class JsonWriter {
 public:
  JsonWriter(char* out, size_t capacity) : out_(out), capacity_(capacity) {}

  void beginObject();
  void endObject();
  void beginArray(const char* name);
  void endArray();

  void text(const char* name, std::string_view value);
  void number(const char* name, int64_t value);
  void boolean(const char* name, bool value);
  // With at most three digits behind the point. Only for values that isNumber() accepts.
  void decimal(const char* name, double value);
  static bool isNumber(double value);

  size_t size() const { return size_; }
  bool fits() const { return size_ <= capacity_; }

 private:
  void put(char c);
  void put(std::string_view text);
  void digits(uint64_t value);
  void name(const char* name);

  char* out_;
  size_t capacity_;
  size_t size_ = 0;
  bool needsComma_ = false;
};

}  // namespace otc
