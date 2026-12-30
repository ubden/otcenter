#include "pins.h"

#include <cstring>

#include "text.h"

namespace otc {

namespace {

// Room for the fields around the pins: {"v":1,"seq":9007199254740992,"full":false,"pins":[]}
constexpr size_t kFrameSize = 64;
constexpr double kLongestValue = -8999999999999.875;

bool isAddress(std::string_view text) {
  if (text.empty() || text.size() > 24) return false;
  for (char c : text) {
    const bool isLetter = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z');
    const bool isDigit = c >= '0' && c <= '9';
    if (!isLetter && !isDigit && c != '.' && c != '_' && c != '-') return false;
  }
  return true;
}

std::string_view word(Direction direction) {
  switch (direction) {
    case Direction::In:
      return "in";
    case Direction::Out:
      return "out";
    case Direction::Other:
      break;
  }
  return "other";
}

}  // namespace

// Copies the text, so that the program may pass one that does not live long.
bool PinList::keep(std::string_view& text, size_t maxCharacters) {
  const auto* bytes = reinterpret_cast<const uint8_t*>(text.data());
  size_t size = 0;
  for (size_t characters = 0; size < text.size() && characters < maxCharacters; ++characters) {
    const size_t length = utf8Size(bytes + size, text.size() - size);
    size += length > 0 ? length : 1;
  }
  if (size > sizeof texts_ - textSize_) return false;
  if (size > 0) memcpy(texts_ + textSize_, text.data(), size);
  text = std::string_view(texts_ + textSize_, size);
  textSize_ += size;
  return true;
}

bool PinList::add(const Pin& pin) {
  if (count_ == kMaxPins || !isAddress(pin.address)) return false;
  for (size_t i = 0; i < count_; ++i) {
    if (entries_[i].pin.address == pin.address) return false;
  }
  const size_t textsBefore = textSize_;
  Entry entry;
  entry.pin = pin;
  if (keep(entry.pin.address, 24) && keep(entry.pin.name, 60) && keep(entry.pin.function, 40) &&
      keep(entry.pin.unit, 12)) {
    Entry longest = entry;
    if (pin.source != Source::None) set(longest, true, pin.isAnalog ? kLongestValue : 1);
    JsonWriter measure(nullptr, 0);
    writePin(measure, longest);
    const size_t size = measure.size() + 1;
    if (kFrameSize + reportSize_ + size <= kMessageLimit) {
      reportSize_ += size;
      entries_[count_++] = entry;
      return true;
    }
  }
  textSize_ = textsBefore;
  return false;
}

void PinList::set(Entry& entry, bool isKnown, double number) {
  entry.value.isKnown = isKnown && JsonWriter::isNumber(number);
  entry.value.number = entry.value.isKnown ? number : 0;
}

bool PinList::setWritten(uint8_t number, bool level) {
  for (size_t i = 0; i < count_; ++i) {
    Entry& entry = entries_[i];
    if (entry.pin.source != Source::Written || entry.pin.number != number) continue;
    set(entry, true, level ? 1 : 0);
    return true;
  }
  return false;
}

bool PinList::setTold(std::string_view address, bool hasValue, double value) {
  for (size_t i = 0; i < count_; ++i) {
    Entry& entry = entries_[i];
    if (entry.pin.source != Source::Told || entry.pin.address != address) continue;
    // A level is 0 or 1; anything else is no value.
    set(entry, hasValue && (entry.pin.isAnalog || value == 0 || value == 1), value);
    return true;
  }
  return false;
}

void PinList::look(Board& board) {
  for (size_t i = 0; i < count_; ++i) {
    Entry& entry = entries_[i];
    if (entry.pin.source == Source::Level) {
      const int level = board.readLevel(entry.pin.number);
      set(entry, level == 0 || level == 1, level);
    } else if (entry.pin.source == Source::Analog) {
      double value = 0;
      const bool isKnown = board.readAnalog(entry.pin.number, value);
      set(entry, isKnown, value);
    }
  }
}

bool PinList::hasNews() const {
  for (size_t i = 0; i < count_; ++i) {
    if (isNews(entries_[i])) return true;
  }
  return false;
}

void PinList::writePin(JsonWriter& json, const Entry& entry) {
  const Pin& pin = entry.pin;
  json.beginObject();
  json.text("a", pin.address);
  json.text("d", word(pin.direction));
  if (pin.isAnalog) json.boolean("an", true);
  if (entry.value.isKnown) json.decimal("v", entry.value.number);
  if (!pin.unit.empty()) json.text("u", pin.unit);
  if (!pin.function.empty()) json.text("f", pin.function);
  if (!pin.name.empty()) json.text("n", pin.name);
  json.endObject();
}

void PinList::write(JsonWriter& json, bool isFull) const {
  json.boolean("full", isFull);
  json.beginArray("pins");
  for (size_t i = 0; i < count_; ++i) {
    if (isFull || isNews(entries_[i])) writePin(json, entries_[i]);
  }
  json.endArray();
}

void PinList::markTold() {
  for (size_t i = 0; i < count_; ++i) {
    entries_[i].told = entries_[i].value;
    entries_[i].wasTold = true;
  }
}

}  // namespace otc
