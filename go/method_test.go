package conv

import (
	"strconv"
	"testing"
)

func TestMethodCostChooseMethodReplays(t *testing.T) {
	cost := replayExact(t, "method_cost", func(a []string) (string, error) {
		v, e := MethodCost(methodOf(a[0]), usizeOf(a[1]), usizeOf(a[2]), a[3] == "1")
		return strconv.FormatUint(uint64(v), 10), e
	})
	choice := replayExact(t, "choose_method", func(a []string) (string, error) {
		v, e := ChooseMethod(usizeOf(a[0]), usizeOf(a[1]), a[2] == "1", a[3] == "1")
		return v.String(), e
	})
	wantCounts(t, "method_cost", cost, 660, 30, 0)
	wantCounts(t, "choose_method", choice, 440, 12, 0)
}
