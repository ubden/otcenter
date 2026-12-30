// The example, compiled and run with a stand-in for the Arduino core.
#include "../../examples/Dolum/Dolum.ino"
#include "check.h"

TEST(the_example_reports_what_it_does) {
  FakeBoard& board = arduinoBoard();
  board.levels[kDoor] = 1;
  board.measured[kPressure] = 1200;
  setup();
  const auto run = [&] {
    for (int i = 0; i < 200; ++i) {
      loop();
      board.tick += 10;
    }
  };
  run();
  board.broker.send("otc/v1/dolum-1/cmd/pins", R"({"v":1,"id":"1","every_ms":200,"for_s":60})");
  run();
  board.levels[kDoor] = 0;
  run();
  CHECK((board.written == std::vector<std::pair<int, bool>>{{kValve, false}, {kValve, true}}));
  // The change of the door comes first, what the program does about it a moment later.
  std::string all;
  for (const Published& p : board.broker.published) all += p.text;
  CHECK(all.find(R"({"a":"GPIO25","d":"out","v":1,"n":"Vana"})") != std::string::npos);
  CHECK(all.find(R"({"a":"GPIO4","d":"in","v":0,"n":"Kapı"})") != std::string::npos);
}
