/* Included only by harness.c, so the fixed gate checks the document too. It uses the
 * harness names, registration counts and invoke functions declared before the include. */
#ifndef FLUIDNETWORK_XLL_TEST_DOCS_H
#define FLUIDNETWORK_XLL_TEST_DOCS_H
#include <stddef.h>
#include <stdio.h>
#include <string.h>
static int docs_result(char *line, size_t capacity, const char *formula,
                       const XLOPER12 *value) {
    int written = -1;
    if (value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum) {
        written = snprintf(line, capacity, "%s = #NUM!", formula);
    } else if (value != NULL && value->xltype == xltypeNum) {
        written = snprintf(line, capacity, "%s = %.12g", formula, value->val.num);
    } else if (value != NULL && value->xltype == xltypeMulti &&
               value->val.array.rows == 1 && value->val.array.columns == 2 &&
               value->val.array.lparray != NULL) {
        const XLOPER12 *pair = value->val.array.lparray;
        if (pair[0].xltype == xltypeNum && pair[1].xltype == xltypeNum) {
            written = snprintf(line, capacity, "%s = %.12g, %.12g", formula,
                               pair[0].val.num, pair[1].val.num);
        }
    }
    return written >= 0 && (size_t)written < capacity;
}

static int docs_examples(HMODULE dll, char lines[4][256]) {
    const double emitter[] = {0.2, 0.5, 9};
    const double reynolds[] = {0.01, 0.1, 0.000001};
    const double minor[] = {0.01, 0.1, 2};
    const double invalid[] = {-1, 0.5, 9};
    return docs_result(lines[0], 256, "FLUIDNETWORK.EMITTER_FLOW(0.2,0.5,9)",
                       invoke_emitter_flow(dll, emitter, NULL, NULL)) &&
           docs_result(lines[1], 256, "FLUIDNETWORK.REYNOLDS(0.01,0.1,0.000001)",
                       invoke_reynolds(dll, reynolds, NULL, NULL)) &&
           docs_result(lines[2], 256, "FLUIDNETWORK.MINOR_LOSS(0.01,0.1,2)",
                       invoke_minor_loss(dll, minor, NULL, NULL)) &&
           docs_result(lines[3], 256, "FLUIDNETWORK.EMITTER_FLOW(-1,0.5,9)",
                       invoke_emitter_flow(dll, invalid, NULL, NULL)) &&
           strstr(lines[3], "#NUM!") != NULL;
}

static int docs_functions(const char *line, unsigned *documented) {
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        char token[128];
        int written = snprintf(token, sizeof token, "| `FLUIDNETWORK.%s` |", names[i]);
        if (written < 0 || (size_t)written >= sizeof token) { return 0; }
        if (strncmp(line, token, strlen(token)) == 0) { ++documented[i]; }
    }
    return 1;
}

typedef struct { int state; size_t example; } DocsBlock;
static int docs_block(DocsBlock *block, const char *line, size_t number,
                      char expected[4][256]) {
    const char marker[] = "<!-- expected output of the XLL harness example -->";
    if (strcmp(line, marker) == 0) {
        if (block->state != 0) { return 0; }
        block->state = 1;
        return 1;
    }
    if (block->state == 0 || block->state == 3) { return 1; }
    const char *wanted = "```text";
    if (block->state == 2) { wanted = block->example < 4 ? expected[block->example] : "```"; }
    if (strcmp(line, wanted) != 0) {
        (void)fprintf(stderr, "docs/excel-xll.md:%llu: first differing example line\nexpected: %s\nfound: %s\n", (unsigned long long)number, wanted, line);
        return 0;
    }
    if (block->state == 1) { block->state = 2; }
    else if (block->example == 4) { block->state = 3; }
    else { ++block->example; }
    return 1;
}

static int docs_compare(FILE *file, char expected[4][256]) {
    char line[4096];
    unsigned documented[sizeof names / sizeof names[0]] = {0};
    size_t number = 0;
    DocsBlock block = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        ++number;
        line[strcspn(line, "\r\n")] = '\0';
        if (!docs_functions(line, documented) || !docs_block(&block, line, number, expected)) { return 0; }
    }
    if (ferror(file) != 0 || block.state != 3) {
        (void)fprintf(stderr, "docs/excel-xll.md: missing or incomplete example block\n");
        return 0;
    }
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (documented[i] != 1 || seen[i] != 1) {
            (void)fprintf(stderr, "docs/excel-xll.md: FLUIDNETWORK.%s needs one table row and one registration\n", names[i]);
            return 0;
        }
    }
    return 1;
}

static int docs_check(HMODULE dll) {
    char expected[4][256];
    if (!docs_examples(dll, expected)) { return 0; }
    for (size_t i = 0; i < 4; ++i) { (void)puts(expected[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) {
        (void)fprintf(stderr, "missing document: docs/excel-xll.md\n");
        return 0;
    }
    int ok = docs_compare(file, expected);
    if (fclose(file) != 0) { ok = 0; }
    if (ok) { (void)puts("XLL document: 33 function rows and example match"); }
    return ok;
}
#endif
