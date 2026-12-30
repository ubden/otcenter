// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/cores/esp8266/umm_malloc/umm_heap_select.h
// Without a second heap in the menu UMM_HEAP_IRAM is not defined and this does nothing, as here.
#pragma once

class HeapSelectIram {
 public:
  HeapSelectIram() {}
  ~HeapSelectIram() {}
};
