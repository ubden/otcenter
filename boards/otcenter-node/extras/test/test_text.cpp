// Names, digits, signatures, JSON.
#include <cmath>
#include <cstring>
#include <limits>
#include <string>

#include "check.h"
#include "otc/json_reader.h"
#include "otc/json_writer.h"
#include "otc/text.h"
#include "windows_crypto.h"
#include "fake_board.h"

using namespace otc;

TEST(names_and_ids) {
  CHECK(isNodeName("dolum-1") && isNodeName(std::string(32, 'a')));
  for (const char* wrong : {"", "+", "#", "a/b", "Dolum", "a b", "\xC5\x9F"}) CHECK(!isNodeName(wrong));
  CHECK(!isNodeName(std::string(33, 'a')) && !isNodeName(std::string_view("a\0b", 3)));
  CHECK(isId("7f3a") && isId("7F") && isId(std::string(32, '0')));
  CHECK(!isId("") && !isId("x1") && !isId("1/2") && !isId(std::string(33, '0')));
}

TEST(hexadecimal_digits) {
  uint8_t out[2];
  CHECK(readHex("0aFf", out, 2) && out[0] == 0x0A && out[1] == 0xFF);
  CHECK(!readHex("0aF", out, 2) && !readHex("0aFg", out, 2) && !readHex("0aFf0", out, 2));
}

TEST(base64_is_strict) {
  uint8_t out[8];
  CHECK(readBase64("MAYC", out, 8) == 3 && out[0] == 0x30 && out[1] == 6 && out[2] == 2);
  CHECK(readBase64("MA==", out, 8) == 1 && readBase64("MAY=", out, 8) == 2);
  for (const char* wrong : {"", "MAY", "MB==", "MAZ=", "M===", "====", "MA=C", "MAY=MAYC", "MA Y", "MAY\n"}) {
    CHECK(readBase64(wrong, out, 8) == 0);
  }
  CHECK(readBase64("MAYCMAYCMAYC", out, 8) == 0);
}

TEST(signatures_in_der_form) {
  uint8_t out[64];
  const uint8_t small[] = {0x30, 6, 2, 1, 1, 2, 1, 2};
  CHECK(readDerSignature(small, 8, out) && out[31] == 1 && out[63] == 2 && out[0] == 0);
  const uint8_t wrong[][8] = {
      {0x31, 6, 2, 1, 1, 2, 1, 2},     // No sequence.
      {0x30, 7, 2, 1, 1, 2, 1, 2},     // Longer than it is.
      {0x30, 6, 2, 5, 1, 2, 1, 2},     // The first number reaches over the end.
      {0x30, 6, 2, 1, 1, 2, 2, 2},     // The second one does.
      {0x30, 6, 2, 1, 0x81, 2, 1, 2},  // Negative.
      {0x30, 6, 2, 2, 0, 1, 2, 1},     // A zero too many, and the end is missing.
      {0x30, 6, 2, 0, 2, 2, 1, 2},     // An empty number.
  };
  for (const auto& der : wrong) CHECK(!readDerSignature(der, 8, out));
  CHECK(!readDerSignature(small, 0, out) && !readDerSignature(small, 7, out));
  // Real ones: the sizes of r and s differ from signature to signature.
  const SigningKey key;
  for (int i = 0; i < 200; ++i) {
    const std::string text = "job " + std::to_string(i);
    std::vector<uint8_t> der = key.sign(text);
    uint8_t hash[32];
    Sha256 sha;
    sha.begin();
    sha.add(reinterpret_cast<const uint8_t*>(text.data()), text.size());
    sha.end(hash);
    CHECK(readDerSignature(der.data(), der.size(), out) && verifyP256(key.publicKey(), hash, out));
    hash[i % 32] ^= 1;
    CHECK(!verifyP256(key.publicKey(), hash, out));
  }
}

TEST(utf8) {
  const auto size = [](const char* text) {
    return utf8Size(reinterpret_cast<const uint8_t*>(text), strlen(text));
  };
  CHECK(size("a") == 1 && size("ı") == 2 && size("€") == 3 && size("😀") == 4);
  for (const char* wrong : {"\x80", "\xC0\x80", "\xC1\xBF", "\xE0\x80\x80", "\xED\xA0\x80", "\xF0\x80\x80\x80",
                            "\xF4\x90\x80\x80", "\xF5\x80\x80\x80", "\xE2\x82", "\xC4", "\xFF"}) {
    CHECK(size(wrong) == 0);
  }
}

TEST(crc_of_the_known_text) { CHECK(crc32(reinterpret_cast<const uint8_t*>("123456789"), 9) == 0xCBF43926u); }

// --- Writer ---

static std::string written(void (*write)(JsonWriter&)) {
  char out[400];
  JsonWriter json(out, sizeof out);
  write(json);
  return json.fits() ? std::string(out, json.size()) : "does not fit";
}

TEST(json_is_written) {
  CHECK(written([](JsonWriter& j) {
          j.beginObject();
          j.number("v", 1);
          j.boolean("full", false);
          j.beginArray("pins");
          for (int i = 0; i < 2; ++i) {
            j.beginObject();
            j.text("a", "GPIO4");
            j.endObject();
          }
          j.endArray();
          j.number("rssi", -61);
          j.endObject();
        }) == R"({"v":1,"full":false,"pins":[{"a":"GPIO4"},{"a":"GPIO4"}],"rssi":-61})");
  // The last name was saved in an old Windows encoding.
  CHECK(written([](JsonWriter& j) { j.text("n", "Kap\"ı\\\n\x01 \xFD"); }) ==
        "\"n\":\"Kap\\\"ı\\\\\\u000a\\u0001 ?\"");
}

TEST(numbers_are_written_short) {
  const auto decimal = [](double value) {
    char out[40];
    JsonWriter json(out, sizeof out);
    json.decimal("v", value);
    return std::string(out + 4, json.size() - 4);
  };
  CHECK(decimal(1650) == "1650" && decimal(0) == "0" && decimal(-0.0001) == "0");
  CHECK(decimal(21.5) == "21.5" && decimal(-0.25) == "-0.25" && decimal(1.0005) == "1.001");
  CHECK(decimal(3.007) == "3.007" && decimal(-8999999999999.0) == "-8999999999999");
  CHECK(!JsonWriter::isNumber(std::numeric_limits<double>::quiet_NaN()));
  CHECK(!JsonWriter::isNumber(HUGE_VAL) && !JsonWriter::isNumber(1e13));
}

TEST(a_full_buffer_is_noticed_and_not_overrun) {
  char out[10];
  memset(out, '#', sizeof out);
  JsonWriter json(out, 9);
  json.beginObject();
  json.text("n", "long text");
  CHECK(!json.fits() && json.size() == 16 && out[9] == '#');
}

// --- Reader ---

// Reads one object with the text "t", the number "n" and anything else.
struct Read {
  bool isRight = false;
  std::string text;
  uint64_t number = 0;
  int others = 0;
};

static Read read(std::string text) {
  Read r;
  JsonReader json(text.data(), text.size());
  std::string_view name;
  while (json.nextField(name)) {
    std::string_view value;
    if (name == "t") {
      if (json.readText(value)) r.text = value;
    } else if (name == "n") {
      json.readNumber(r.number);
    } else {
      json.skipValue();
      ++r.others;
    }
  }
  r.isRight = json.isComplete();
  return r;
}

TEST(json_is_read) {
  Read r = read(" { \"t\" : \"Kapı\" , \"n\" : 42 , \"x\" : [ 1 , { \"y\" : [ ] , \"z\" : { } } , null ] }\r\n");
  CHECK(r.isRight && r.text == "Kapı" && r.number == 42 && r.others == 1);
  CHECK(read("{}").isRight);
  r = read(R"({"t":"\"\\\/\b\f\n\r\t\u0131\u20AC\ud83d\ude00\u0000"})");
  CHECK(r.isRight && r.text == std::string("\"\\/\b\f\n\r\tı€😀\0", 18));
  CHECK(read(R"({"\u0074":"hidden"})").text == "hidden");
  CHECK(read(R"({"n":9007199254740991})").number == (1ull << 53) - 1);
  CHECK(read(R"({"a":-1.5e+10,"b":0,"c":0.25E3,"d":true,"e":false})").others == 5);
}

TEST(broken_json_is_refused) {
  for (const char* text : {
           "", " ", "{", "}", "[]", "1", "\"t\"", "null", "{\"t\"}", "{\"t\":}", "{\"t\":\"a\"", "{\"t\":\"a\",}",
           "{,\"t\":\"a\"}", "{\"t\":\"a\"}}", "{\"t\":\"a\"} x", "{\"t\":\"a\"\"n\":1}", "{t:\"a\"}", "{'t':'a'}",
           "{\"t\":\"a}", "{\"t\":1}", "{\"t\":null}", "{\"n\":\"1\"}", "{\"n\":1.0}", "{\"n\":1e3}", "{\"n\":-1}",
           "{\"n\":-0}", "{\"n\":01}", "{\"n\":+1}", "{\"n\":9007199254740992}", "{\"n\":99999999999999999999999}",
           "{\"x\":01}", "{\"x\":1.}", "{\"x\":.5}", "{\"x\":1e}", "{\"x\":-}", "{\"x\":tru}", "{\"x\":truee}",
           "{\"x\":[1,]}", "{\"x\":[,1]}", "{\"x\":[1 2]}", "{\"x\":[1}", "{\"x\":{\"y\"}}", "{\"x\":{\"y\":1,}}",
           "{\"x\":{1:2}}", "{\"x\":[}]}", "{\"x\":NaN}", "{\"t\":\"\\x\"}", "{\"t\":\"\\u12\"}",
           "{\"t\":\"\\u12G4\"}", "{\"t\":\"\\ud800\"}", "{\"t\":\"\\udc00\"}", "{\"t\":\"\\ud800\\u0041\"}",
           "{\"t\":\"\\ud800\\n\"}", "{\"t\":\"\n\"}", "{\"t\":\"\xFF\"}", "{\"t\":\"\xC3\"}", "{\"\xED\xA0\x80\":1}",
           "\xEF\xBB\xBF{}", "{\"t\":\"\\", "{\"t\":\"\\u", "{\"t\":\"\\ud83d\\", "{}{}", "{\"x\":1,,\"n\":1}",
       }) {
    if (read(text).isRight) {
      printf("  accepted: %s\n", text);
      CHECK(false);
    }
  }
  CHECK(!read(std::string("{\"t\":\"a\0b\"}", 11)).isRight);
  CHECK(!read(std::string("{}\0", 3)).isRight);
}

TEST(every_cut_of_a_message_is_refused) {
  const std::string whole = R"({"t":"a\u0131\"b","n":12,"x":[{"y":[true,null,-1.5e3]},"z"]})";
  CHECK(read(whole).isRight);
  for (size_t size = 0; size < whole.size(); ++size) CHECK(!read(whole.substr(0, size)).isRight);
}

TEST(depth_has_a_limit) {
  const auto nested = [](size_t depth) {
    return "{\"x\":" + std::string(depth, '[') + std::string(depth, ']') + "}";
  };
  CHECK(read(nested(16)).isRight && !read(nested(17)).isRight);
  CHECK(!read("{\"x\":" + std::string(8000, '[')).isRight);
  std::string objects = "{\"x\":";
  for (int i = 0; i < 1000; ++i) objects += "{\"a\":";
  CHECK(!read(objects).isRight);
}
