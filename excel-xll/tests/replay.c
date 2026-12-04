/* Included by harness.c: the gate builds that translation unit. */
#include <stdlib.h>
#include <inttypes.h>
static int replay(HMODULE module, const char *path);
static int replay(HMODULE module, const char *path) {
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL: missing results file\n"); return 1; }
    (void)module;
    (void)fclose(file);
    (void)fprintf(stderr, "XLL: fixture replay not implemented\n");
    return 1;
}
