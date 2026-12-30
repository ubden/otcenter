// The settings files that OTCenter hands out. The two in from_server come from the tests of
// otc-server, which fail when the server writes them differently.
#include <OtcNode.h>

#include "check.h"

// A digit behind an octal escape is what one of the tests is about.
#pragma warning(disable : 4125)

namespace {

bool same(const char* a, const char* b) { return a && b && strcmp(a, b) == 0; }

std::string repeated(const char* text, int count) {
  std::string all;
  while (count-- > 0) all += text;
  return all;
}

}  // namespace

#define otcenterConfig usualConfig
#include "from_server/usual.h"
#undef otcenterConfig

TEST(a_board_begins_with_the_file_from_the_server) {
  const otc::Config config = usualConfig();
  CHECK(same(config.name, "dolum-1") && same(config.broker, "192.0.2.5") && config.port == 8883);
  CHECK(config.brokerCertificate == repeated("5c", 32));
  CHECK(config.loadKey == "04" + repeated("a1", 64) && config.loadCertificate == repeated("b2", 32));
  CHECK(same(OTC_TIME_SERVER, "pool.ntp.org"));
  // These are left to a person.
  CHECK(same(OTC_WIFI_NAME, "") && same(OTC_WIFI_PASSWORD, "") && same(config.password, ""));
  FakeBoard board;
  otc::Node node(board);
  CHECK(node.begin(config));
}

#undef OTC_NAME
#undef OTC_WIFI_NAME
#undef OTC_WIFI_PASSWORD
#undef OTC_BROKER
#undef OTC_BROKER_PORT
#undef OTC_PASSWORD
#undef OTC_BROKER_CERTIFICATE
#undef OTC_LOAD_KEY
#undef OTC_LOAD_CERTIFICATE
#undef OTC_TIME_SERVER

#define otcenterConfig hostileConfig
#include "from_server/hostile.h"
#undef otcenterConfig

// The compiler reads back what the device was called, and nothing else has got into the file.
// The build knows trigraphs, as old compilers do.
TEST(nothing_in_a_device_breaks_out_of_its_file) {
  const char kEvil[] =
      "a\"b\\ \?\?/ \?\?' */ /* 7\n#error x\r\xe2\x80\xa8\xe2\x80\xae\x01" "7\xc5\x9f\\";
  const otc::Config config = hostileConfig();
  CHECK(same(config.name, kEvil) && same(config.broker, kEvil) && same(config.brokerCertificate, kEvil));
  CHECK(same(config.loadKey, kEvil) && same(config.loadCertificate, kEvil));
  CHECK(same(OTC_TIME_SERVER, kEvil) && same(config.password, ""));
}
