I will inspect the four language gate scripts and repository gate-step conventions.
I will change only missing-tool behavior, add the isolated regression gate step, and record the change log.
I will run focused checks for absent tools and inspect the diff; the full gate is deferred by this run's limit.
The new gate step passed in standalone mode after removing its dependency on the parent gate helper.
Next I will check exact searches, shell syntax, file modes, and the complete scoped diff.
The focused gate step and shell syntax checks pass; all four source scripts retain mode 100644.
I will finish with the scoped search and diff checks; the full gate remains deferred to the factory run.
