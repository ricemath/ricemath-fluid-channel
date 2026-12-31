I will inspect the repository rules and the retained language parity implementation.
I will correct the reported environment mapping lint issue without changing behavior.
I will check the affected code with focused validation; the factory will run the full gate.
Replaced the environment dictionary unpacking with mapping union; Ruff and refurb pass. mw-test routed Python commands to cargo, so the focused Python check scripts will run directly.
Finished: Ruff and refurb pass; language self-test, coverage check and C exports check pass (313 functions, 13 languages). The focused gap regression rejects stale entries and verifies shrinking; check_pages and its self-test pass. Full gate deferred to the factory as instructed.
