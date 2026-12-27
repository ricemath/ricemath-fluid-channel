Plan: add use Math::RiceMath::FluidChannel qw(...) line to each printing Perl example in docs/perl.md; make perl/t example test write each block to a file and run perl alone; keep outputs unchanged. Run only focused tests.
perl_page_imports.pl run: docs/perl.md edited; next rewrite 20-docs.t batch part
built capi .so via cargo --offline -p ricemath-fluid-channel-capi; target/ is build output (not commit)
20-docs.t rewritten, passes; checking 22-pod/30/check_pages
last: 20-docs.t passes (178 tests); committing; gate not run (budget), perl/t 22-pod 30 pass
