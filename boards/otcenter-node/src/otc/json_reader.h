// A strict reader for messages that are one JSON object.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

namespace otc {

// Works inside the buffer: texts are decoded in place, so the buffer cannot be read twice.
// Goes through the fields once and in their order:
//
//   JsonReader json(text, size);
//   std::string_view name;
//   while (json.nextField(name)) { ... exactly one of readText, readNumber, skipValue ... }
//   if (!json.isComplete()) ... nothing that was read may be used
//
// A value of another type than asked for is an error, and after an error nothing more is read.
class JsonReader {
 public:
  JsonReader(char* text, size_t size) : text_(text), size_(size) {}

  bool nextField(std::string_view& name);
  bool readText(std::string_view& value);
  // Whole numbers from 0 to 2^53 - 1, which every JSON reader keeps exactly.
  bool readNumber(uint64_t& value);
  bool skipValue();

  // The object has ended, nothing follows it, and there was no error.
  bool isComplete();

 private:
  static constexpr unsigned kMaxDepth = 16;
  enum class Place : uint8_t { Before, Inside, After, Failed };

  bool fail();
  void skipSpace();
  // The next character without taking it; 0 at the end. A real zero is not valid anywhere.
  char peek() const { return at_ < size_ ? text_[at_] : '\0'; }
  bool take(char expected);
  bool takeWord(std::string_view word);
  bool takeText(std::string_view& value);
  bool takeEscape(size_t& out);
  bool takeUnit(uint32_t& unit);
  bool takeNumber(std::string_view& digits);
  bool takeName(std::string_view& name);
  bool skipScalar();

  char* text_;
  size_t size_;
  size_t at_ = 0;
  Place place_ = Place::Before;
  bool isFirst_ = true;
};

}  // namespace otc
