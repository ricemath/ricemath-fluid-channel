# Worker notes: FCHAN-REFACTORY-5-FLUIDCHANNELCGO-TEST-STEP

Plan: clear the go::govet finding in go/cgo/fluidchannelcgo_test.go and go/step.go,
lower their counts in tools/lint/baseline.txt, keep behaviour and arithmetic unchanged,
then run tools/gate.sh until GATE GREEN.

- Started: reading baseline.txt and the two Go files.
