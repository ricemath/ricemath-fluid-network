package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func headlossReplays[T Float](t *testing.T) {
	t.Helper()
	c := counts(replayEntry(t, "hazen_williams_loss", func(a []T) ([2]T, error) { return HazenWilliamsLoss(a[1], a[2], a[3], a[4]) }))
	if c != [3]int{130, 4, 60} {
		t.Fatal(c)
	}
	want := [3]int{9, 1, 0}
	if is32[T]() {
		want[1] = 2
	}
	if c := counts(replay(t, "hazen_williams_resistance", func(a []T) (T, error) { return HazenWilliamsResistance(a[0], a[1], a[2]) })); c != want {
		t.Fatal(c)
	}
}

func TestHazenWilliamsLossHazenWilliamsResistanceReplays(t *testing.T) {
	headlossReplays[float64](t)
	headlossReplays[float32](t)
}

func TestHazenWilliamsLossProperties(t *testing.T) {
	for _, q := range []float64{1e-6, 0.03, 0.7, 12} {
		h := val(HazenWilliamsLoss(q, 750, 0.25, 110))
		n := val(HazenWilliamsLoss(-q, 750, 0.25, 110))
		if n != [2]float64{-h[0], h[1]} {
			t.Fatal(q, h, n)
		}
	}
	for _, c := range [][4]float64{{0.04, 300, 0.2, 120}, {0.02, 500, 0.15, 100}} {
		h := val(HazenWilliamsLoss(c[0], c[1], c[2], c[3]))
		twice := val(HazenWilliamsLoss(c[0], 2*c[1], c[2], c[3]))
		r, e := HazenWilliamsResistance(c[1], c[2], c[3])
		if e != nil || twice != [2]float64{2 * h[0], 2 * h[1]} || rel(h[0], r*math.Pow(c[0], hwExponent)) >= 1e-14 || rel(h[1], hwExponent*h[0]/c[0]) >= 1e-14 {
			t.Fatal(c, h, twice, r, e)
		}
		small, e := HazenWilliamsLoss(float32(c[0]), float32(c[1]), float32(c[2]), float32(c[3]))
		if e != nil || rel(float64(small[0]), h[0]) >= 1e-5 || rel(float64(small[1]), h[1]) >= 1e-5 {
			t.Fatal(small, e)
		}
	}
	h := val(HazenWilliamsLoss(0.05, 500, 0.2, 100))[0]
	if val(HazenWilliamsLoss(0.05, 500, 0.2, 140))[0] >= h || val(HazenWilliamsLoss(0.05, 500, 0.3, 100))[0] >= h {
		t.Fatal("monotonicity")
	}
}

func TestHazenWilliamsLossZeroAndErrors(t *testing.T) {
	z, e := HazenWilliamsLoss(float32(0), 10, 0.1, 120)
	if e != nil || math.Float32bits(z[0]) != 0 || math.Float32bits(z[1]) != 0 {
		t.Fatal(z, e)
	}
	for i, name := range []string{"q", "length", "diameter", "c"} {
		a := [4]float64{1, 1, 1, 1}
		a[i] = math.NaN()
		_, e := HazenWilliamsLoss(a[0], a[1], a[2], a[3])
		if invalidName(e) != name {
			t.Fatal(name, e)
		}
	}
	if _, e := HazenWilliamsResistance(1.0, 1, 0); invalidName(e) != "c" {
		t.Fatal(e)
	}
	if _, e := HazenWilliamsResistance(float32(1e30), 1e-6, 1); !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
}
