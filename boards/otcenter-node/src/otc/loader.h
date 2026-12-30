// Loads a program: chapter 3 of the contract, from cmd/load to the order to restart.
#pragma once

#include <cstddef>
#include <cstdint>
#include <string_view>

#include "board.h"
#include "image.h"
#include "json_writer.h"
#include "sizes.h"
#include "job_memory.h"

namespace otc {

enum class Answer : uint8_t { Accepted, Fetching, Ready, Refused, Failed };

enum class Why : uint8_t {
  None,
  Signature,
  Device,
  Chip,
  Version,
  Expired,
  Replayed,
  Size,
  Space,
  Hash,
  Download,
  Busy,
  Load,
  Storage,
};

struct Reply {
  char id[kMaxId + 1] = "";
  Answer answer = Answer::Refused;
  Why why = Why::None;
  uint32_t done = 0;  // Bytes, only with Fetching.
  uint32_t size = 0;

  static Reply of(std::string_view id, Answer answer, Why why = Why::None);
  void write(JsonWriter& json) const;
};

// What the board must know before it takes a program.
struct Trust {
  bool isKnown = false;
  uint8_t key[kKeySize] = {};
  uint8_t certificate[kHashSize] = {};
};

class Loader {
 public:
  Loader(Board& board, Memory& memory) : board_(board), memory_(memory) {}

  // `name` and `facts` must live as long as the loader.
  void begin(const char* name, const Facts& facts, const Trust& trust);

  // Answers cmd/load. `job` is changed. Up to 1.1 seconds for the signature and the flash.
  Reply take(std::string_view id, char* job, size_t jobSize, std::string_view signature,
             bool isOnTrial, uint64_t now);
  // Goes on with the download: up to 20 ms and one more block of the flash, at the end once up
  // to 2 seconds.
  void poll(uint64_t now);
  // What there is to say about the download; false when nothing is due.
  bool news(Reply& reply, uint64_t now);
  // Answers cmd/restart: None when the program of this load may start now. Up to 1 second for
  // the signature.
  Why release(std::string_view load, std::string_view signature, uint64_t now);
  // Whether cmd/confirm was signed for the running program `elf`. Up to 1 second.
  Why mayConfirm(std::string_view elf, std::string_view signature, uint64_t now);
  // Notes in the memory of the board which program is about to start.
  void noteStart();

 private:
  enum class Stage : uint8_t { Idle, Accepted, Fetching, Ready, Failed };

  struct Job {
    std::string_view device;
    std::string_view mac;
    std::string_view chip;
    std::string_view url;
    uint8_t sha256[kHashSize];
    uint64_t size;
    uint64_t until;
    uint64_t number;
  };

  void addToHash(std::string_view text);
  bool isHashSigned(std::string_view signature);
  Why checkWord(std::string_view word, std::string_view elf, std::string_view signature,
                uint64_t now);
  void rest(uint32_t start, uint64_t now);
  bool isFetching() const { return stage_ == Stage::Accepted || stage_ == Stage::Fetching; }
  static bool read(char* text, size_t size, Job& job);
  Why check(const Job& job) const;
  bool isOver(uint64_t now) const;
  void startDownload(uint64_t now);
  // Whether there may be more to read at once.
  bool readOnce(uint64_t now);
  bool store(const uint8_t* bytes, size_t size);
  Why examine();
  void finish(Why why);

  Board& board_;
  Memory& memory_;
  const char* name_ = "";
  const Facts* facts_ = nullptr;
  Trust trust_;

  Stage stage_ = Stage::Idle;
  char id_[kMaxId + 1] = "";
  Reply said_;  // The last answer, for a command that comes twice.
  char url_[kMaxUrl + 1] = "";
  uint8_t sha256_[kHashSize] = {};
  uint32_t size_ = 0;
  uint32_t received_ = 0;
  uint64_t until_ = 0;
  uint64_t deadline_ = 0;  // The same moment on the clock that nobody can set back.
  uint64_t movedAt_ = 0;
  uint64_t restUntil_ = 0;  // No signature is checked before.
  bool isStoring_ = false;
  bool hasSaidProgress_ = false;
  uint64_t saidAt_ = 0;
  Why failure_ = Why::None;
  ImageHead head_;
  uint8_t piece_[1024];
};

}  // namespace otc
