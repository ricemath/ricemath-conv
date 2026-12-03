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
	t.Logf("method_cost: %+v; choose_method: %+v", cost, choice)
	if cost.Rows != 660 || cost.ErrorRows != 30 || cost.XRows != 0 || choice.Rows != 440 || choice.ErrorRows != 12 || choice.XRows != 0 {
		t.Fatal(cost, choice)
	}
}

func TestMethodCostOverlapAddCanFallAtBlockChange(t *testing.T) {
	for _, c := range []bool{false, true} {
		for _, row := range [][3]uint{{4, 32, 6176}, {5, 64, 6144}} {
			if must(OaBlockLen(59, row[0])) != row[1] || must(MethodCost(MethodOverlapAdd, 59, row[0], c)) != row[2] {
				t.Fatal(row)
			}
		}
	}
}

func TestMethodCostChooseMethodSaturatedTiesUnavailableAndEmptyOrder(t *testing.T) {
	for _, c := range []bool{false, true} {
		for _, nk := range []uint{1, 2, ^uint(0)} {
			if must(MethodCost(MethodDirect, ^uint(0), nk, c)) != ^uint(0) || must(ChooseMethod(^uint(0), nk, c, true)) != MethodDirect {
				t.Fatal("saturation")
			}
			for _, m := range []Method{MethodFft, MethodOverlapAdd} {
				if _, e := MethodCost(m, ^uint(0), nk, c); !errorMatches("NoValue", e) {
					t.Fatal(e)
				}
			}
		}
		half := uint(1) << (strconv.IntSize - 2)
		for _, m := range []Method{MethodDirect, MethodFft, MethodOverlapAdd} {
			if must(MethodCost(m, half, half, c)) != ^uint(0) {
				t.Fatal("tie")
			}
		}
		if must(ChooseMethod(half, half, c, true)) != MethodDirect {
			t.Fatal("tie order")
		}
		for _, row := range [][2]uint{{0, 0}, {0, 1}, {1, 0}} {
			name := "nx"
			if row[0] != 0 {
				name = "nk"
			}
			for _, m := range []Method{MethodDirect, MethodFft, MethodOverlapAdd} {
				if _, e := MethodCost(m, row[0], row[1], c); nameOf(t, e) != name {
					t.Fatal(e)
				}
			}
			for _, finite := range []bool{false, true} {
				if _, e := ChooseMethod(row[0], row[1], c, finite); nameOf(t, e) != name {
					t.Fatal(e)
				}
			}
		}
	}
}
