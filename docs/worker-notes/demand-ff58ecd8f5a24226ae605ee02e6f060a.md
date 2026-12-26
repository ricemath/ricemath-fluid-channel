# Worker notes: FCHAN-ALPINE-JOB-QUOTES-THE-CORE-PATH
- Plan: make the Alpine job scripts in .github/workflows/release-ci.yml free of single quotes, using escaped double quotes in --config args.
- Add tests/alpine_config_quotes.rs check (script has no ' ; sh-expanded arg gives quoted path). Old form must fail.
- Gate failure: the test reads .github/workflows/release-ci.yml, which is absent from the unpacked crate package. Need to make the test work in package too.
