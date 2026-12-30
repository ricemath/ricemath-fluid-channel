# Release workflows

- cpan.yml: each job that calls `cpanm` installs it first and sets PERL5LIB and PATH.
- maven.yml: each Java job uses the setup-java step (Temurin 25) and `$JAVA_HOME` of that step.
- c-release.yml: `LIB_WASM_PACKAGE` and `LIB_REPLAY_EXAMPLE` are defined in the top `env:` part.
- The other release workflows (release, npm, wheels, nuget) were read; no further fault was found.
- A new test, `tests/workflow_programs.rs`, checks the `$LIB_` names and the installed programs.
