// Everything the library needs from the chip. The rules of the contract are not here: they are
// in the portable part, which is tested on a computer.
//
// No function may wait for the network or for a person. The longest time that a call may take
// stands next to it; "short" means less than a millisecond.
#pragma once

#include <cstddef>
#include <cstdint>

#include "sizes.h"

namespace otc {

// What does not change while the program runs. Texts end with a zero; empty means unknown.
struct Facts {
  char chip[17] = "";     // As in the contract: "esp32s3", "esp8266".
  char mac[18] = "";      // "34:85:18:00:11:22": the factory address of the Wi-Fi station.
  char project[33] = "";  // From the description inside the program.
  char version[33] = "";
  char slot[17] = "";     // "ota_0"; empty on an ESP8266.
  // Major * 100 + minor, or -1.
  int32_t revision = -1;
  // SHA-256 of the ELF file from the description of the running program. An ESP8266 has none:
  // there the library calculates its own value from readRunningProgram().
  bool hasElf = false;
  uint8_t elf[kHashSize] = {};
  // The chip goes back to the old program by itself when a new one is not marked as valid.
  bool canReturn = false;
  // The running program has not been marked as valid yet.
  bool onTrial = false;
};

enum class Reset : uint8_t {
  Unknown,
  PowerOn,
  External,
  Software,
  Panic,
  InterruptWatchdog,
  TaskWatchdog,
  Watchdog,
  DeepSleep,
  Brownout,
  PowerGlitch,
  CpuLockup,
};

// A value that the chip cannot tell stays -1, or 0 for the signal, and is not reported.
struct Health {
  int64_t heap = -1;
  int64_t heapMinimum = -1;
  int64_t largestBlock = -1;
  int32_t signal = 0;  // dBm, always negative.
  Reset reset = Reset::Unknown;
  bool hasCrashRecord = false;
};

struct LinkTarget {
  const char* host = nullptr;
  uint16_t port = 0;
  // SHA-256 of the certificate (DER) that the server must show, or null for a connection
  // without encryption. Any other certificate, also one that a known authority has signed,
  // must end the connection before a single byte is sent.
  const uint8_t* certificate = nullptr;
};

enum class LinkState : uint8_t { Opening, Open, Closed };

enum class Fetch : uint8_t {
  Waiting,  // Nothing has come since the last call.
  Data,
  End,      // The server has sent everything it had announced.
  Failed,   // Network, certificate, or an answer other than 200. Redirects are not followed.
};

enum class Stored : uint8_t { Found, Nothing, Failed };

class Board {
 public:
  // --- Time and chance. Short.

  // Milliseconds since the chip started. May overflow after 49.7 days.
  virtual uint32_t milliseconds() = 0;
  // Seconds since 1970, or false as long as the clock has not been set by a time server.
  virtual bool utc(int64_t& seconds) = 0;
  virtual void random(uint8_t* out, size_t size) = 0;
  // Lets the system work for a moment. Only used in the last seconds before a restart.
  virtual void pause(uint32_t milliseconds) = 0;

  // --- The watchdog. Short.

  // From now on the chip restarts when feedWatchdog() is not called for about 30 seconds.
  virtual void startWatchdog() = 0;
  virtual void feedWatchdog() = 0;

  // --- One connection to the MQTT broker, with TCP or TLS.

  // Whether the board has an address in the network. Short.
  virtual bool hasNetwork() = 0;
  // Begins to connect and returns. `target` is valid during the call only.
  virtual void openLink(const LinkTarget& target) = 0;
  // Also does the next step of opening. The arithmetic of a TLS handshake cannot be divided at
  // will: a few of these calls take tenths of a second, on an ESP8266 up to some seconds.
  virtual LinkState linkState() = 0;
  // Number of bytes, 0 when there are none now, -1 when the connection has ended. Up to 5 ms.
  virtual int readLink(uint8_t* out, size_t capacity) = 0;
  // Number of bytes that were taken, 0 when none can be taken now, -1 when the connection has
  // ended. After a 0 the next call brings the same bytes again, as mbedTLS demands. Up to 5 ms.
  virtual int writeLink(const uint8_t* bytes, size_t size) = 0;
  // Also ends an attempt to connect. Without one it does nothing.
  virtual void closeLink() = 0;

  // --- Hash and signature.

  // One hash at a time. Short for up to 1 KB. A new beginning may come without an end.
  virtual void beginHash() = 0;
  virtual void addToHash(const uint8_t* bytes, size_t size) = 0;
  virtual void endHash(uint8_t out[kHashSize]) = 0;
  // ECDSA on the curve P-256. The key is an uncompressed point (04, x, y), the signature
  // 32 bytes of r and 32 bytes of s. A key that is no point of the curve gives false.
  // Up to 1 second, once for each signed command.
  virtual bool isSigned(const uint8_t key[kKeySize], const uint8_t hash[kHashSize],
                        const uint8_t signature[kSignatureSize]) = 0;

  // --- One download over HTTPS.

  // Begins and returns. The server must
  // show exactly the certificate with this SHA-256. False when the address cannot be used.
  virtual bool openDownload(const char* url, const uint8_t certificate[kHashSize]) = 0;
  // `size` is only set with Data, and is then not 0. Up to 5 ms; at the beginning, during the TLS
  // handshake, as long as linkState().
  virtual Fetch readDownload(uint8_t* out, size_t capacity, size_t& size) = 0;
  virtual void closeDownload() = 0;

  // --- The free program slot. Nothing here but selectProgram() may change the next start.

  // Bytes that the free slot can take; 0 without one. Short.
  virtual uint32_t programRoom() = 0;
  // Replaces whatever is in the free slot. Must not erase the whole slot at once: that takes
  // many seconds.
  virtual bool beginProgram(uint32_t size) = 0;
  // Up to 1 KB. About 50 ms when a block of the flash has to be erased first.
  virtual bool writeProgram(const uint8_t* bytes, size_t size) = 0;
  // Everything was written, and its hash was right. Up to 2 seconds.
  virtual bool endProgram() = 0;
  // Gives up what was begun. Without a beginning it does nothing.
  virtual void dropProgram() = 0;
  // The next start takes the program from the free slot. Up to 2 seconds.
  virtual bool selectProgram() = 0;

  // --- The running program.

  virtual bool confirmProgram() = 0;
  // Bytes of the running program as they lie in the flash. Only used without Facts::hasElf.
  virtual bool readRunningProgram(uint32_t at, uint8_t* out, size_t size) = 0;
  // On a chip this does not return.
  virtual void restart() = 0;
  // Gives up the program on trial and starts the one before. On a chip this does not return.
  virtual void returnToOldProgram() = 0;

  // --- Two small records that survive a restart, a power cut and a new program.

  // They must lie in different blocks of the flash, or be written so that a power cut leaves
  // the old content. Up to 100 ms.
  virtual Stored readRecord(uint8_t which, uint8_t* out, size_t size) = 0;
  virtual bool writeRecord(uint8_t which, const uint8_t* bytes, size_t size) = 0;

  // --- What the board tells about itself. Short.

  virtual void describe(Facts& facts) = 0;
  virtual void measure(Health& health) = 0;
  // The address in the network as text, or an empty one.
  virtual void address(char* out, size_t capacity) = 0;

  // --- Pins. Short.

  // The name of a pin on the wire, for example "GPIO4", or "A0" on an ESP8266.
  virtual void pinName(uint8_t pin, char* out, size_t capacity) = 0;
  // 0 or 1, or -1 when the input stage of the pin is off and its level cannot be known.
  virtual int readLevel(uint8_t pin) = 0;
  virtual void writeLevel(uint8_t pin, bool level) = 0;
  // Up to 0.2 ms.
  virtual bool readAnalog(uint8_t pin, double& value) = 0;
  // "mV", or an empty text for plain steps of the converter.
  virtual const char* analogUnit(uint8_t pin) = 0;

 protected:
  ~Board() = default;
};

}  // namespace otc
