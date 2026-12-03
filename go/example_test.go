package conv_test

import (
	"errors"
	"fmt"

	conv "github.com/ricemath/ricemath-conv-rust/go"
)

func ExampleOutputLen() {
	// docs:start
	n, err := conv.OutputLen(1, 1, conv.ModeFull)
	if err != nil {
		panic(err)
	}
	fmt.Printf("samples=%d\n", n)
	// docs:end

	// Output:
	// samples=1
}

func ExampleCircularConvolve() {
	x := []conv.Real[float64]{{Value: 1.5}}
	k := []conv.Real[float64]{{Value: -2.25}}
	out := make([]conv.Real[float64], len(x))
	n, err := conv.CircularConvolve(x, k, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("samples=%d value=%.10g\n", n, out[0].Value)
	// Output:
	// samples=1 value=-3.375
}

func ExampleMethodCost() {
	cost, err := conv.MethodCost(conv.MethodDirect, 1, 1, false)
	if err != nil {
		panic(err)
	}
	fmt.Printf("real operations=%d\n", cost)
	// Output:
	// real operations=2
}

func ExampleComputeOverlapSave() {
	x := []conv.Real[float64]{{Value: 1}, {Value: 2}, {Value: 3}}
	k := []conv.Real[float64]{{Value: 0}, {Value: 1}, {Value: 0.5}}
	need, err := conv.StreamScratchLen(uint(len(k)), 1)
	if err != nil {
		panic(err)
	}
	scratch := make([]conv.Complex[float64], need)
	history := make([]conv.Real[float64], len(k)-1)
	out := make([]conv.Real[float64], len(x)+len(k)-1)
	n, err := conv.ComputeOverlapSave(x, k, 1, out, scratch, history)
	if err != nil {
		panic(err)
	}
	fmt.Printf("samples=%d\n", n)
	for _, sample := range out[:n] {
		fmt.Printf("%.10g\n", sample.Value)
	}
	// Output:
	// samples=5
	// 0
	// 1
	// 2.5
	// 4
	// 1.5
}

func Example_errors() {
	// docs:start
	_, err := conv.OutputLen(1, 2, conv.ModeValid)
	fmt.Printf("invalid input=%t\n", errors.Is(err, conv.ErrInvalidInput))
	var input *conv.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("argument=%s reason=%s\n", input.Name, input.Reason)
	}
	fmt.Printf("%v\n", err)
	// docs:end

	// Output:
	// invalid input=true
	// argument=nk reason=mode valid needs nk <= nx
	// invalid input nk: mode valid needs nk <= nx
}
