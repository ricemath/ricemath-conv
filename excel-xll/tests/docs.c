/* Included by harness.c so the gate checks the documentation on every XLL run. */
static int example_line(HMODULE module, const char *name, struct Operands *operands,
                        char *line, size_t capacity) {
    const XLOPER12 *value = invoke(module, name, operands);
    int count = snprintf(line, capacity, "%s:", name);
    if (value == NULL || count < 0 || (size_t)count >= capacity) { return 0; }
    size_t used = (size_t)count;
    if (value->xltype == xltypeErr && value->val.err == xlerrNum) {
        count = snprintf(line + used, capacity - used, " #NUM!");
        return count >= 0 && (size_t)count < capacity - used;
    }
    if (value->xltype != xltypeMulti || value->val.array.rows != 1 ||
        value->val.array.columns < 1 || value->val.array.lparray == NULL) { return 0; }
    for (int32_t i = 0; i < value->val.array.columns; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype != xltypeNum) { return 0; }
        count = snprintf(line + used, capacity - used, " %.12g", cell->val.num);
        if (count < 0 || (size_t)count >= capacity - used) { return 0; }
        used += (size_t)count;
    }
    return 1;
}
static int make_example(HMODULE module, char lines[4][256]) {
    XLOPER12 xcells[4] = {0}; XLOPER12 kcells[2] = {0};
    for (size_t i = 0; i < 4; ++i) {
        xcells[i].xltype = xltypeNum; xcells[i].val.num = (double)(i + 1);
    }
    kcells[0].xltype = xltypeNum; kcells[0].val.num = 0.5;
    kcells[1].xltype = xltypeNum; kcells[1].val.num = 0.25;
    struct Operands operands = {0};
    operands.x = range(xcells, 4); operands.k = range(kcells, 2);
    if (!example_line(module, "convolve", &operands, lines[0], 256) ||
        !example_line(module, "circular_correlate", &operands, lines[1], 256)) { return 0; }
    kcells[0].val.num = 1; operands.k = range(kcells, 1); operands.a = 1;
    if (!example_line(module, "wiener_deconvolve", &operands, lines[2], 256)) { return 0; }
    operands.k = range(kcells, 2); operands.x = range(xcells, 1); operands.a = 2;
    return example_line(module, "convolve", &operands, lines[3], 256);
}
static int doc_difference(size_t number, const char *expected, const char *found) {
    (void)fprintf(stderr, "XLL docs: example line %llu differs\nexpected: %s\nfound: %s\n",
                  (unsigned long long)number, expected, found);
    return 1;
}
static int read_doc_example(FILE *file, char expected[4][256]) {
    char line[2048];
    if (fgets(line, sizeof line, file) == NULL || strcmp(line, "```text\n") != 0) {
        return doc_difference(0, "```text", "missing text block after marker");
    }
    for (size_t i = 0; i < 4; ++i) {
        if (fgets(line, sizeof line, file) == NULL) { return doc_difference(i + 1, expected[i], "<EOF>"); }
        line[strcspn(line, "\r\n")] = '\0';
        if (strcmp(line, expected[i]) != 0) { return doc_difference(i + 1, expected[i], line); }
    }
    if (fgets(line, sizeof line, file) == NULL || strcmp(line, "```\n") != 0) {
        return doc_difference(5, "```", "missing closing fence or extra example line");
    }
    return 0;
}
static int scan_doc(FILE *file, char expected[4][256]) {
    unsigned documented[sizeof names / sizeof names[0]] = {0};
    char line[2048]; int examples = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
            char row[160]; (void)snprintf(row, sizeof row, "| `%s` |", names[i]);
            if (strncmp(line, row, strlen(row)) == 0) { ++documented[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->\n") == 0) {
            if (++examples != 1 || read_doc_example(file, expected) != 0) { return 1; }
        }
    }
    if (ferror(file) != 0 || examples != 1) {
        (void)fprintf(stderr, "XLL docs: missing example marker or read failure\n"); return 1;
    }
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (documented[i] != 1 || seen[i] != 1) {
            (void)fprintf(stderr, "XLL docs: expected one registered function row for %s\n", names[i]); return 1;
        }
    }
    return 0;
}
static int check_docs(HMODULE module) {
    char expected[4][256] = {{0}};
    if (!make_example(module, expected)) {
        (void)fprintf(stderr, "XLL docs: could not evaluate exported UDF example\n"); return 1;
    }
    for (size_t i = 0; i < 4; ++i) { (void)puts(expected[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL docs: cannot open docs/excel-xll.md\n"); return 1; }
    int status = scan_doc(file, expected);
    if (fclose(file) != 0) { return 1; }
    return status;
}
