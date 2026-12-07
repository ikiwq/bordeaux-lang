#include "runtime.h"

#include "stdio.h"
#include "stdlib.h"
#include "string.h"

void print(str_t s) { printf("%.*s", s.len, s.ptr); }
void println(str_t s) { printf("%.*s\n", s.len, s.ptr); }

str_t itoa(int i) {
  char buf[12];
  int n = snprintf(buf, sizeof(buf), "%d", i);
  if (n <= 0) {
    n = 0;
  }

  char *ptr = malloc((size_t)n);
  if (ptr == NULL) {
    return (str_t){.len = 0, .ptr = NULL};
  }
  memcpy(ptr, buf, (size_t)n);

  return (str_t){.len = (size_t)n, .ptr = ptr};
}

str_t str_concat(str_t s1, str_t s2) {
  char *ptr = malloc(s1.len + s2.len);
  memcpy(ptr, s1.ptr, s1.len);
  memcpy(ptr + s1.len, s2.ptr, s2.len);
  return (str_t){.len = s1.len + s2.len, .ptr = ptr};
}
