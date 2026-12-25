#ifndef RICEMATH_XLL_REPLAY_H
#define RICEMATH_XLL_REPLAY_H
#include <minwindef.h>
int xll_replay_coverage(HMODULE module);
int xll_uncertain_replay(HMODULE module);
int xll_replay(HMODULE module, const char *path);
#endif
