// The examples, compiled as they stand and run against the simulated chip and a broker.
#include <Arduino.h>
#include <OtcNode.h>
#include <otcenter_config.h>
#if defined(ESP32)
#include <WiFi.h>
#endif

#include "check.h"
#include "chip.h"

namespace basic {
#include "../../../examples/Basic/Basic.ino"
}
#if defined(ESP32)
namespace machine {
#include "../../../examples/Machine/Machine.ino"
}
namespace dolum {
#include "../../../examples/Dolum/Dolum.ino"
}
#else
namespace relays {
#include "../../../examples/Esp8266/Esp8266.ino"
}
#endif

namespace {

void run(void (*loop)(), uint32_t milliseconds) {
  for (uint32_t i = 0; i < milliseconds; i += 10) {
    loop();
    network();
    chip.tick += 10;
  }
}

bool hasSaid(const FakeBroker& broker, const char* text) {
  for (const Published& p : broker.published) {
    if (p.text.find(text) != std::string::npos) return true;
  }
  return false;
}

}  // namespace

TEST(basic_shows_three_pins) {
  chip = {};
  FakeBroker broker;
  chip.server.broker = &broker;
  chip.levels[basic::kDoor] = LOW;
  basic::setup();
  run(basic::loop, 3000);
  CHECK(basic::node.isOnline());
  // The other tests may have left a hint about a pin.
  if (strcmp(basic::node.problem(), otc::chip::hint()) != 0) printf("  %s\n", basic::node.problem());
  CHECK(strcmp(basic::node.problem(), otc::chip::hint()) == 0);
  CHECK(!broker.isBroken);
  CHECK(chip.levels[basic::kValve] == HIGH);
  CHECK(hasSaid(broker, "\"n\":\"Kapı\"") && hasSaid(broker, "\"n\":\"Basınç\"") && hasSaid(broker, "\"n\":\"Vana\""));
  CHECK(hasSaid(broker, "\"online\":true"));
  // Nobody can set a pin from outside.
  broker.send("otc/v1/dolum-1/cmd/pins", R"({"v":1,"id":"1","every_ms":200,"for_s":60,"pins":[{"a":"GPIO5","v":0}]})");
  broker.send("otc/v1/dolum-1/cmd/write", R"({"v":1,"id":"2","a":"GPIO5","v":0})");
  run(basic::loop, 1000);
  CHECK(chip.levels[basic::kValve] == HIGH);
  otc::chip::board().closeLink();
}

#if defined(ESP32)
TEST(the_machine_runs_on_without_a_network) {
  using namespace machine;
  chip = {};
  FakeBroker broker;
  chip.server.broker = &broker;
  chip.levels[kStart] = HIGH;
  chip.levels[kStop] = chip.levels[kFull] = LOW;
  machine::setup();
  const auto press = [] {
    chip.levels[kStart] = LOW;
    run(machine::loop, 100);
    chip.levels[kStart] = HIGH;
    run(machine::loop, 100);
  };
  run(machine::loop, 2000);
  CHECK(chip.levels[kNetworkLamp] == HIGH && chip.levels[kPump] == LOW);

  // The network goes while the pump runs.
  press();
  CHECK(chip.levels[kPump] == HIGH);
  chip.hasAddress = false;
  chip.server.endsThen = true;
  run(machine::loop, 5000);
  CHECK(chip.levels[kNetworkLamp] == LOW && chip.levels[kPump] == HIGH);
  chip.levels[kFull] = HIGH;
  run(machine::loop, 50);
  CHECK(chip.levels[kPump] == LOW);
  chip.levels[kFull] = LOW;
  // A second filling that never ends becomes a fault, and only a person takes it away.
  press();
  CHECK(chip.levels[kPump] == HIGH);
  run(machine::loop, 21000);
  CHECK(chip.levels[kPump] == LOW && chip.levels[kFaultLamp] == HIGH);
  press();
  CHECK(chip.levels[kPump] == LOW);
  chip.levels[kStop] = HIGH;
  run(machine::loop, 50);
  chip.levels[kStop] = LOW;
  CHECK(chip.levels[kFaultLamp] == LOW);

  chip.server.endsThen = false;
  chip.hasAddress = true;
  broker.published.clear();
  run(machine::loop, 40000);
  CHECK(chip.levels[kNetworkLamp] == HIGH && machine::node.isOnline());
  CHECK(hasSaid(broker, R"({"a":"fillings","d":"in","an":true,"v":1,"u":"adet","n":"Dolum sayısı")"));
  otc::chip::board().closeLink();
}

TEST(the_machine_is_safe_before_a_trial_ends) {
  chip = {};
  chip.state = ESP_OTA_IMG_PENDING_VERIFY;
  chip.levels[machine::kPump] = HIGH;
  // A node of its own: the one of the sketch has begun already.
  static OtcNode node;
  node.output(machine::kPump, "Pompa");
  node.safeState([] { node.write(machine::kPump, false); });
  node.begin(otcenterConfig());
  chip.hasAddress = false;
  for (int i = 0; i < 1700; ++i) {
    chip.tick += 100;
    node.loop();
  }
  CHECK(chip.returns == 0 && chip.levels[machine::kPump] == HIGH);
  for (int i = 0; i < 200; ++i) {
    chip.tick += 100;
    node.loop();
  }
  CHECK(chip.returns == 1 && chip.levels[machine::kPump] == LOW);
}
#else
TEST(the_relay_board_switches_by_its_button) {
  using namespace relays;
  chip = {};
  FakeBroker broker;
  chip.server.broker = &broker;
  chip.levels[kButton] = HIGH;
  relays::setup();
  run(relays::loop, 2000);
  CHECK(chip.levels[kLamp] == HIGH && chip.levels[kRelay1] == LOW);
  chip.levels[kButton] = LOW;
  run(relays::loop, 100);
  chip.levels[kButton] = HIGH;
  run(relays::loop, 100);
  CHECK(chip.levels[kRelay1] == HIGH && chip.levels[kRelay2] == LOW);
  run(relays::loop, 4000);
  CHECK(chip.levels[kRelay2] == HIGH);
  chip.levels[kButton] = LOW;
  run(relays::loop, 100);
  CHECK(chip.levels[kRelay1] == LOW && chip.levels[kRelay2] == LOW);
  CHECK(!broker.isBroken && hasSaid(broker, "\"chip\":\"esp8266\""));
  otc::chip::board().closeLink();
}
#endif
