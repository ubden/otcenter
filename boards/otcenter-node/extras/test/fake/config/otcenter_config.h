// The settings of the sketches in the tests, in the place where a person puts a filled copy of
// otcenter_config.example.h.
#pragma once

#define otcenterConfig exampleConfig
#include <otcenter_config.example.h>
#undef otcenterConfig

inline otc::Config otcenterConfig() {
  otc::Config config = exampleConfig();
  config.password = "secret";
#if defined(ESP32)
  // SHA-256 of "certificate of the server", see server.h.
  config.brokerCertificate = "3bae85db4a30abec9b34fb3fcd1a63dd855c786f98cc3c2acc3facef8d8c73ef";
#else
  config.brokerCertificate = nullptr;
#endif
  return config;
}
