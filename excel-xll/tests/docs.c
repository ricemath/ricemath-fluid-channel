/* Included by harness.c so the fixed gate build also runs the document checks. */
#include "xll_abi.h"
#include <libloaderapi.h>
#include <stdio.h>
#include <string.h>

static int docs_number(char *line, size_t capacity, const char *name, const XLOPER12 *answer) {
    if (answer == NULL || answer->xltype != xltypeNum) {
        (void)fprintf(stderr, "document example: %s did not return a number\n", name);
        return 1;
    }
    (void)snprintf(line, capacity, "%s = %.12g", name, answer->val.num);
    (void)puts(line);
    return 0;
}
static int docs_example(HMODULE module, char lines[4][128]) {
    XLOPER12 *(WINAPI *area)(XLOPER12 *, double) = NULL;
    XLOPER12 *(WINAPI *energy)(XLOPER12 *, double, double, double) = NULL;
    XLOPER12 *(WINAPI *weir)(double, double, double, double) = NULL;
    FARPROC address = GetProcAddress(module, "xll_flow_area");
    memcpy((void *)&area, (const void *)&address, sizeof(area));
    address = GetProcAddress(module, "xll_specific_energy");
    memcpy((void *)&energy, (const void *)&address, sizeof(energy));
    address = GetProcAddress(module, "xll_rectangular_weir_discharge");
    memcpy((void *)&weir, (const void *)&address, sizeof(weir));
    if (area == NULL || energy == NULL || weir == NULL) {
        (void)fprintf(stderr, "document example: missing export\n"); return 1;
    }
    XLOPER12 cells[5] = {0}; XLOPER12 section = {.xltype = xltypeMulti};
    section.val.array.lparray = cells; section.val.array.rows = 1; section.val.array.columns = 5;
    for (size_t i = 0; i < 5; ++i) { cells[i].xltype = xltypeNum; }
    cells[0].val.num = 3;
    int failed = docs_number(lines[0], sizeof(lines[0]), "FLUIDCHANNEL.FLOW_AREA", area(&section, 1));
    failed |= docs_number(lines[1], sizeof(lines[1]), "FLUIDCHANNEL.SPECIFIC_ENERGY", energy(&section, 1, 2, 9.81));
    failed |= docs_number(lines[2], sizeof(lines[2]), "FLUIDCHANNEL.RECTANGULAR_WEIR_DISCHARGE", weir(2, .5, .62, 9.81));
    const XLOPER12 *answer = area(&section, -1);
    if (answer == NULL || answer->xltype != xltypeErr || answer->val.err != xlerrNum) {
        (void)fprintf(stderr, "document example: negative depth did not return #NUM!\n"); return 1;
    }
    (void)snprintf(lines[3], sizeof(lines[3]), "FLUIDCHANNEL.FLOW_AREA (depth -1) = #NUM!");
    (void)puts(lines[3]); return failed;
}
typedef struct {
    char expected[4][128];
    unsigned number;
    unsigned example_line;
    int state;
    int difference;
} DocsBlock;
static void docs_line(DocsBlock *block, const char *line) {
    if (block->state == 0) {
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { block->state = 1; }
        return;
    }
    if (block->state == 1) {
        if (strcmp(line, "```text") == 0) { block->state = 2; }
        else if (line[0] != '\0') { block->state = -1; }
        return;
    }
    if (block->state != 2) { return; }
    if (strcmp(line, "```") == 0) { block->state = 3; return; }
    const char *expected = block->example_line < 4 ? block->expected[block->example_line] : "<end of example>";
    if (block->difference == 0 && strcmp(line, expected) != 0) {
        (void)fprintf(stderr, "docs/excel-xll.md:%u: first differing example line\nexpected: %s\nactual:   %s\n",
                      block->number, expected, line);
        block->difference = 1;
    }
    ++block->example_line;
}
static int xll_docs(HMODULE module) {
    static const char *const names[] = {
#define UDF(fn, id, shape, help) "`FLUIDCHANNEL." #id "`",
#include "udf_list.h"
#undef UDF
    };
    unsigned found[sizeof(names) / sizeof(names[0])] = {0};
    DocsBlock block = {0};
    int failed = docs_example(module, block.expected);
    FILE *document = fopen("docs/excel-xll.md", "r");
    if (document == NULL) { (void)fprintf(stderr, "document check: cannot open docs/excel-xll.md\n"); return 1; }
    char line[2048];
    while (fgets(line, sizeof(line), document) != NULL) {
        ++block.number; line[strcspn(line, "\r\n")] = '\0';
        for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
            if (strncmp(line, "| `FLUIDCHANNEL.", 15) == 0 && strstr(line, names[i]) != NULL) { ++found[i]; }
        }
        docs_line(&block, line);
    }
    if (ferror(document) != 0) { failed = 1; }
    (void)fclose(document);
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        if (found[i] != 1) { (void)fprintf(stderr, "document function table: %s occurs %u times\n", names[i], found[i]); failed = 1; }
    }
    if (block.state != 3 || block.example_line != 4) {
        (void)fprintf(stderr, "document example: missing or incomplete text block (read %u lines)\n", block.example_line); failed = 1;
    }
    return failed | block.difference;
}
