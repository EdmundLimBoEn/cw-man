// Debug traces are disabled in the worklet. Keep WASI file imports out of the module.
#include <stdio.h>
#define fprintf(...) ((void)0)
#define fputc(...) ((void)0)
