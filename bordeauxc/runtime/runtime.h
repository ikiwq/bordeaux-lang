#include "stddef.h"

typedef struct {
  int len;
  const char *ptr;
} str_t;

#define STR_LIT(lit)                                                           \
  (str_t) { .len = sizeof(lit) - 1, .ptr = lit }

void print(str_t s);
void println(str_t s);

str_t itoa(int i);

str_t str_concat(str_t s1, str_t s2);
