I will inspect the four language gate scripts and repository gate-step conventions.
I will change only missing-tool behavior, add the isolated regression gate step, and record the change log.
I will run focused checks for absent tools and inspect the diff; the full gate is deferred by this run's limit.
The new gate step passed in standalone mode after removing its dependency on the parent gate helper.
Next I will check exact searches, shell syntax, file modes, and the complete scoped diff.
