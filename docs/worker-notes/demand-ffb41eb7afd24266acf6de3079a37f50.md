I will inspect the existing MATLAB documentation and package changes against the row scope.
The requested correction is to reduce MATLAB and package files to the 400-line budget while preserving behavior.
I will run the focused Octave tests and tools/gate.sh, then report their results.
The reported budget includes documentation; reflow preserves all content and checked example blocks. Focused Octave tests and the full gate are running.
Octave suite passed with zero fixture differences; gate hit a read-only external staticcheck cache. Retrying gate with caches in /tmp.
