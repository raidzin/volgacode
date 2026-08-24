#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

typedef struct Code {
  uint32_t len;
  unsigned char *data_ptr;
  char *err;
} Code;

struct Code *generate_code(const char *data, const char *code_type, unsigned int size);

void free_code(struct Code *code);
