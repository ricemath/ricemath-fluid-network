package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func mex(v float64) Measured[float64] { return ExactMeasured(v) }

// Scenario Nominal bit equality (power-law group): test numbers only.
func TestPowerGroupNominalBits(t *testing.T) {
	q, l, d, c := 0.05, 120.0, 0.3, 110.0
	hw, err := HazenWilliamsLoss(q, l, d, c)
	if err != nil {
		t.Fatal(err)
	}
	u, err := HazenWilliamsLossU(mex(q), mex(l), mex(d), mex(c))
	if err != nil || math.Float64bits(u[0].Value) != math.Float64bits(hw[0]) || u[0].StdDev != 0 || u[1].StdDev != 0 {
		t.Fatalf("hw %v %v", u, err)
	}
	rhw, err := HazenWilliamsLossRhw(q, l, d, c)
	if err != nil {
		t.Fatal(err)
	}
	ur, err := HazenWilliamsLossRhwU(mex(q), mex(l), mex(d), mex(c))
	if err != nil || ur[0].Value != rhw[0] || ur[1].Value != rhw[1] {
		t.Fatalf("rhw %v %v", ur, err)
	}
	mn, err := ManningLoss(q, l, d, 0.012)
	if err != nil {
		t.Fatal(err)
	}
	um, err := ManningLossU(mex(q), mex(l), mex(d), mex(0.012))
	if err != nil || um[0].Value != mn[0] || um[1].StdDev != 0 {
		t.Fatalf("manning %v %v", um, err)
	}
}

// Scenario Nominal bit equality (minor loss and resistance): test numbers only.
func TestPowerGroupNominalBitsMinor(t *testing.T) {
	q, l, d, c := 0.05, 120.0, 0.3, 110.0
	ml, err := MinorLoss(q, d, 1.5)
	if err != nil {
		t.Fatal(err)
	}
	uml, err := MinorLossU(mex(q), mex(d), mex(1.5))
	if err != nil || uml[0].Value != ml[0] || uml[1].Value != ml[1] {
		t.Fatalf("minor %v %v", uml, err)
	}
	r, err := HazenWilliamsResistance(l, d, c)
	if err != nil {
		t.Fatal(err)
	}
	ures, err := HazenWilliamsResistanceU(mex(l), mex(d), mex(c))
	if err != nil || ures.Value != r || ures.StdDev != 0 {
		t.Fatalf("resistance %v %v", ures, err)
	}
}

// Scenario Native derivatives and units: gradient against a central difference.
func TestPowerGroupGradients(t *testing.T) {
	x := []float64{0.05, 120, 0.3, 110}
	sd := []float64{0.001, 1, 0.002, 2}
	p, err := HazenWilliamsLossPropagate(x, sd, nil)
	if err != nil || len(p[0].Gradient) != 4 {
		t.Fatal(err)
	}
	for i := range x {
		hi, lo := append([]float64(nil), x...), append([]float64(nil), x...)
		e := 1e-6 * x[i]
		hi[i] += e
		lo[i] -= e
		a, errA := HazenWilliamsLoss(hi[0], hi[1], hi[2], hi[3])
		if errA != nil {
			t.Fatal(errA)
		}
		b, errB := HazenWilliamsLoss(lo[0], lo[1], lo[2], lo[3])
		if errB != nil {
			t.Fatal(errB)
		}
		want := (a[0] - b[0]) / (2 * e)
		if math.Abs(p[0].Gradient[i]-want) > 1e-6*math.Abs(want) {
			t.Fatalf("input %d gradient %v want %v", i, p[0].Gradient[i], want)
		}
	}
	// correlation 1 between q and c raises or lowers the deviation: both forms agree.
	corr := [][]float64{{1, 0, 0, 0.5}, {0, 1, 0, 0}, {0, 0, 1, 0}, {0.5, 0, 0, 1}}
	pc, err := HazenWilliamsLossPropagate(x, sd, corr)
	if err != nil || pc[0].StdDev == p[0].StdDev {
		t.Fatalf("correlation unused %v %v", pc, err)
	}
	m := []Measured[float64]{{x[0], sd[0]}, {x[1], sd[1]}, {x[2], sd[2]}, {x[3], sd[3]}}
	u, err := HazenWilliamsLossU(m[0], m[1], m[2], m[3])
	if err != nil || u[0].StdDev != p[0].StdDev {
		t.Fatalf("U %v vs propagate %v", u[0].StdDev, p[0].StdDev)
	}
}

// Scenario Rust boundary parity: q near zero and invalid inputs.
func TestPowerGroupBoundaries(t *testing.T) {
	u, err := MinorLossU(Measured[float64]{0.001, 0.01}, mex(0.2), mex(1.5))
	if err != nil || u[0].Err != nil || u[0].Warning == nil || u[0].Warning.Kind != "near_limit" || u[1].Err == nil {
		t.Fatalf("minor near zero %v %v", u, err)
	}
	h, err := HazenWilliamsLossU(Measured[float64]{0, 0.01}, mex(100), mex(0.3), mex(100))
	if err != nil || h[0].Err != nil || h[1].Err == nil {
		t.Fatalf("hw near zero %v %v", h, err)
	}
	_, err = ManningLossU(mex(0.1), mex(-1), mex(0.3), mex(0.012))
	var ie *InvalidInputError
	if !errors.As(err, &ie) {
		t.Fatalf("want InvalidInputError, got %v", err)
	}
	_, err = MinorLossU(Measured[float64]{0.1, -1}, mex(0.3), mex(1))
	var se *InvalidStdDevError
	if !errors.As(err, &se) {
		t.Fatalf("want InvalidStdDevError, got %v", err)
	}
	_, err = MinorLossPropagate([]float64{0.1, 0.3, 1}, []float64{0, 0, 0}, [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}})
	var ce *InvalidCorrelationError
	if !errors.As(err, &ce) {
		t.Fatalf("want InvalidCorrelationError, got %v", err)
	}
}
