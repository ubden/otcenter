// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/cores/esp8266/StackThunk.h
// The real macro is assembler that changes the stack; this one counts, so that the tests see
// what runs where.
#pragma once

#include <cstdint>

extern "C" {
void stack_thunk_add_ref();
void stack_thunk_del_ref();
uint32_t stack_thunk_get_refcnt();
void fake_enter_stack();
void fake_leave_stack();
}

#define make_stack_thunk(fcnToThunk)                              \
  void thunk_##fcnToThunk(void (*work)(void*), void* argument) {  \
    fake_enter_stack();                                           \
    fcnToThunk(work, argument);                                   \
    fake_leave_stack();                                           \
  }                                                               \
  extern int thunk_needs_a_semicolon
