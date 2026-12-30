// A test framework of a few lines.
#pragma once

#include <cstdio>

using TestFunction = void (*)();

struct TestCase {
  TestCase(const char* name, TestFunction function);
  const char* name;
  TestFunction function;
  TestCase* next;
};

void failed(const char* file, int line, const char* condition);

#define TEST(name)                              \
  static void name();                           \
  static TestCase name##Case(#name, name);      \
  static void name()

#define CHECK(condition) ((condition) ? (void)0 : failed(__FILE__, __LINE__, #condition))
