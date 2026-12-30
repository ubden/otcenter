#include <cstdlib>

#include "check.h"

namespace {

TestCase* first = nullptr;
int failures = 0;

}  // namespace

TestCase::TestCase(const char* n, TestFunction f) : name(n), function(f), next(first) { first = this; }

void failed(const char* file, int line, const char* condition) {
  ++failures;
  printf("  %s:%d: %s\n", file, line, condition);
}

int main() {
  int count = 0;
  int bad = 0;
  for (TestCase* test = first; test; test = test->next) {
    const int before = failures;
    test->function();
    ++count;
    if (failures == before) continue;
    ++bad;
    printf("FAILED %s\n", test->name);
  }
  printf("%d tests, %d failed\n", count, bad);
  return bad == 0 ? 0 : 1;
}
