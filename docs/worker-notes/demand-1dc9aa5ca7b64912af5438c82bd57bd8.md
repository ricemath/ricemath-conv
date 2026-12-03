Plan: port src/mode.rs to go/mode.go (uint lengths per owner answer), replay helper to go/replay_test.go, tests in go/mode_test.go.
Wrote all three files.
Go toolchain calls (go test, go vet, gofmt) were refused approval in this session: nothing compiled or ran.
Next run: run the focused go test, fix compile errors, run tools/gate.sh, do the mutation try (step 5).
