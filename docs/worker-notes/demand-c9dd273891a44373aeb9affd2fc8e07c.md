Task: FCHAN-UNCERTAIN-REST-1; repair the reported stale C number forms after the base merge.
Read PLAN.md and AGENTS.md, then reproduce the focused generated-document check.
Use the existing generator for derived files; preserve fixtures and unrelated code.
Run the affected generator checks and focused tests only; the full gate is excluded by the task.
Reproduced gen_c_number_forms.py --check failing on docs/c-number-forms.tsv. Regenerated it with the existing generator; only the obsolete direct_step_length uncertainty TODO was removed. Both number-form gate checks now pass; next run the affected C number-form and direct-step uncertainty tests.
Focused C tests passed: number_forms (5) and number_forms_generated (159). The generator changed no C code or generated tests; this is a one-row documentation synchronization.
Complete: number-form gate step passed, all 170 focused Rust/C binding tests passed, and git diff --check passed. Full gate intentionally not run under the session rules; factory validation remains.
