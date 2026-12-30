// The pins that the program has named, and what is reported about them.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

#include "board.h"
#include "json_writer.h"
#include "sizes.h"

namespace otc {

enum class Direction : uint8_t { In, Out, Other };

class PinList {
 public:
  enum class Source : uint8_t {
    Level,    // The chip reads it.
    Analog,   // The chip measures it.
    Written,  // What the program has written last.
    Told,     // The program says it, for example for an expander chip.
    None,     // Has no value, for example a bus line.
  };

  struct Pin {
    std::string_view address;  // 1 to 24 letters, digits, '.', '_' or '-'.
    Direction direction = Direction::Other;
    Source source = Source::None;
    uint8_t number = 0;        // With Level, Analog and Written.
    std::string_view name;
    std::string_view function;
    std::string_view unit;     // Only with analog values.
    bool isAnalog = false;
  };

  // Copies the texts and cuts them at 60, 40 and 12 characters. False when the pin is there
  // already, its address is wrong, or a full report would no longer fit into one message.
  bool add(const Pin& pin);

  // Stores what the program has written or told. False when there is no such pin.
  bool setWritten(uint8_t number, bool level);
  bool setTold(std::string_view address, bool hasValue, double value);

  // Reads all pins that the chip reads itself. Up to 0.2 ms for each analog one.
  void look(Board& board);
  bool hasNews() const;
  // The fields "full" and "pins" of a report.
  void write(JsonWriter& json, bool isFull) const;
  // The report has gone out.
  void markTold();

  size_t count() const { return count_; }

 private:
  struct Value {
    bool isKnown = false;
    double number = 0;
    bool operator!=(const Value& other) const {
      return isKnown != other.isKnown || (isKnown && number != other.number);
    }
  };
  struct Entry {
    Pin pin;
    Value value;
    Value told;
    bool wasTold = false;
  };

  static bool isNews(const Entry& entry) { return !entry.wasTold || entry.value != entry.told; }
  static void writePin(JsonWriter& json, const Entry& entry);
  bool keep(std::string_view& text, size_t maxCharacters);
  static void set(Entry& entry, bool isKnown, double number);

  Entry entries_[kMaxPins];
  size_t count_ = 0;
  // Size of a full report with the longest possible values.
  size_t reportSize_ = 0;
  char texts_[2048];
  size_t textSize_ = 0;
};

}  // namespace otc
