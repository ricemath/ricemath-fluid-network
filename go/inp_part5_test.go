package fluidnetwork

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func inpStorage[T Float](text string) (InpTables[T], error) {
	c, err := InpCounts(text)
	if err != nil {
		return InpTables[T]{}, err
	}
	return InpTables[T]{make([]string, c.Junctions), make([]Junction[T], c.Junctions), make([]string, c.Reservoirs), make([]FixedHead[T], c.Reservoirs), make([]string, c.Tanks), make([]Tank[T], c.Tanks), make([]string, c.Pipes), make([]Pipe[T], c.Pipes)}, nil
}

func inpPick[T Float](text string, kind, i int) (T, error) {
	t, err := inpStorage[T](text)
	if err != nil {
		return 0, err
	}
	o, err := InpRead(text, &t)
	if err != nil {
		return 0, err
	}
	switch kind {
	case 0:
		return t.Junctions[i].Elevation, nil
	case 1:
		return t.Junctions[i].Demand, nil
	case 2:
		return t.Reservoirs[i].Head, nil
	case 3:
		return t.Tanks[i].Elevation, nil
	case 4:
		return t.Tanks[i].InitLevel, nil
	case 5:
		return t.Tanks[i].MinLevel, nil
	case 6:
		return t.Tanks[i].MaxLevel, nil
	case 7:
		return t.Tanks[i].Diameter, nil
	case 8:
		return T(t.Pipes[i].Start), nil
	case 9:
		return T(t.Pipes[i].End), nil
	case 10:
		return t.Pipes[i].Length, nil
	case 11:
		return t.Pipes[i].Diameter, nil
	case 12:
		return t.Pipes[i].Roughness, nil
	case 13:
		return t.Pipes[i].MinorLoss, nil
	case 14:
		if t.Pipes[i].Open {
			return 1, nil
		}
		return 0, nil
	case 15:
		return T(o.Units), nil
	default:
		return T(o.Headloss), nil
	}
}

func part5Replays[T Float](t *testing.T) {
	t.Helper()
	total := 0
	total += replay(t, "inp_counts", func(a []T) (T, error) {
		c, e := InpCounts(inpText(a[0]))
		return T([]int{c.Junctions, c.Reservoirs, c.Tanks, c.Pipes}[intOf(a[1])]), e
	}).rows
	total += replay(t, "inp_read", func(a []T) (T, error) { return inpPick[T](inpText(a[0]), intOf(a[1]), intOf(a[2])) }).rows
	total += replay(t, "flow_unit_factor", func(a []T) (T, error) {
		if a[0] > 9 {
			return 0, &InvalidInputError{"code", "test"}
		}
		return FlowUnitFactor[T](FlowUnits(intOf(a[0]))), nil
	}).rows
	total += replayEntry(t, "manning_loss", func(a []T) ([2]T, error) { return ManningLoss(a[1], a[2], a[3], a[4]) }).rows
	total += replayEntry(t, "minor_loss", func(a []T) ([2]T, error) { return MinorLoss(a[1], a[2], a[3]) }).rows
	total += replayEntry(t, "pipe_loss", func(a []T) ([2]T, error) {
		p := Pipe[T]{Length: a[4], Diameter: a[5], Roughness: a[6], MinorLoss: a[7]}
		return PipeLoss(Law[T]{Kind: LawKind(intOf(a[1])), Viscosity: a[2]}, &p, a[3])
	}).rows
	if total != 338 {
		t.Fatalf("replayed %d rows, want 338", total)
	}
}

func TestInpCountsInpReadFlowUnitFactorLawManningLossMinorLossPipeLossReplays(t *testing.T) {
	t.Run("f64", part5Replays[float64])
	t.Run("f32", part5Replays[float32])
}

func TestInpCountsErrors(t *testing.T) {
	for _, text := range []string{"data", "\n[missing", "[TITLE]\ntext\n[bad"} {
		_, err := InpCounts(text)
		var pe *ParseError
		if !errors.As(err, &pe) || pe.Line != strings.Count(text, "\n")+1 {
			t.Fatalf("%q: %v", text, err)
		}
	}
	c, err := InpCounts("[JUNCTIONS]\nbad number\n[END]\n[bad")
	if err != nil || c.Junctions != 1 {
		t.Fatal(c, err)
	}
}

const part5Text = "; test numbers\n[title]\nround trip\n[junctions]\nJ\t1.23456789 -0.01234567 ignored\n[PIPES]\nP T J 12.3456789 0.123456789 123.456789 0.23456789 cLoSeD\n[reservoirs]\nR 45.6789123 ignored\n[TANKS]\nT 2.3456789 3.4567891 0.4567891 5.6789123 6.7891234\n[options]\nUnits LPS\nHeadloss D-W\n[END]\nignored"

func inpRoundTrip[T Float](t *testing.T) {
	t.Helper()
	expected := []float64{1.23456789, -0.01234567, 45.6789123, 2.3456789, 3.4567891, 0.4567891, 5.6789123, 6.7891234, 2, 0, 12.3456789, 0.123456789, 123.456789, 0.23456789, 0, 5, 1}
	for _, text := range []string{part5Text, strings.ReplaceAll(part5Text, "\n", "\r\n")} {
		for k, want := range expected {
			got, err := inpPick[T](text, k, 0)
			if err != nil || got != T(want) {
				t.Fatalf("kind %d: %v %v", k, got, err)
			}
		}
	}
}
func TestInpReadRoundTrip(t *testing.T) { inpRoundTrip[float64](t); inpRoundTrip[float32](t) }

func TestInpReadWrongSliceLengths(t *testing.T) {
	for i := 0; i < 8; i++ {
		tables, err := inpStorage[float64](part5Text)
		if err != nil {
			t.Fatal(err)
		}
		switch i {
		case 0:
			tables.JunctionIDs = nil
		case 1:
			tables.Junctions = nil
		case 2:
			tables.ReservoirIDs = nil
		case 3:
			tables.Reservoirs = nil
		case 4:
			tables.TankIDs = nil
		case 5:
			tables.Tanks = nil
		case 6:
			tables.PipeIDs = nil
		case 7:
			tables.Pipes = nil
		}
		_, err = InpRead(part5Text, &tables)
		var bad *InvalidInputError
		if !errors.As(err, &bad) || bad.Name != "tables" {
			t.Fatal(i, err)
		}
	}
}

func TestInpReadPlantedErrorLines(t *testing.T) {
	for _, r := range rows[float64]() {
		if r.function == "inp_read" && r.errText != "" {
			_, err := inpPick[float64](inpText(r.args[0]), 0, 0)
			if !errorMatches(r.errText, err) {
				t.Fatal(r.errText, err)
			}
		}
	}
}

func TestFlowUnitFactorExactDefinitions(t *testing.T) {
	for _, c := range []struct {
		unit FlowUnits
		want float64
		ulps uint64
	}{{CFS, math.Pow(0.3048, 3), 1}, {LPS, 0.001, 1}, {MLD, 1000.0 / 86400, 2}} {
		a, b := math.Float64bits(FlowUnitFactor[float64](c.unit)), math.Float64bits(c.want)
		if a < b {
			a, b = b, a
		}
		if a-b > c.ulps {
			t.Fatal(c.unit, a-b)
		}
	}
}

func part5Near(t *testing.T, a, b float64) {
	t.Helper()
	x, y := math.Float64bits(a), math.Float64bits(b)
	if x < y {
		x, y = y, x
	}
	if !isFinite(a) || !isFinite(b) || math.Signbit(a) != math.Signbit(b) || x-y > 4 {
		t.Fatalf("%g != %g", a, b)
	}
}

func TestManningLossMinorLossProperties(t *testing.T) {
	for _, minor := range []bool{false, true} {
		loss := func(q, c float64) [2]float64 {
			t.Helper()
			var v [2]float64
			var err error
			if minor {
				v, err = MinorLoss(q, 0.3, c)
			} else {
				v, err = ManningLoss(q, 240, 0.3, c)
			}
			if err != nil {
				t.Fatal(err)
			}
			return v
		}
		c, scale := 0.02, 4.0
		if minor {
			c, scale = 2.5, 2
		}
		for _, q := range []float64{-17, -0.1, -1e-8, 1e-8, 0.003, 0.1, 2, 17} {
			v, n, d, s := loss(q, c), loss(-q, c), loss(2*q, c), loss(q, 2*c)
			if n[0] != -v[0] || n[1] != v[1] {
				t.Fatal("symmetry", minor, q)
			}
			part5Near(t, v[1], 2*v[0]/q)
			part5Near(t, d[0], 4*v[0])
			part5Near(t, d[1], 2*v[1])
			part5Near(t, s[0], scale*v[0])
			part5Near(t, s[1], scale*v[1])
		}
		for _, q := range []float64{0, math.Copysign(0, -1)} {
			if v := loss(q, c); v[0] != 0 || v[1] != 0 {
				t.Fatal("zero flow", v)
			}
		}
	}
	for _, q := range []float64{-17, -0.1, 0, 0.003, 2} {
		v, e := MinorLoss(q, 0.3, 0)
		if e != nil || v[0] != 0 || v[1] != 0 {
			t.Fatal(v, e)
		}
	}
}

func TestManningLossMinorLossF32AgreesOnFivePipes(t *testing.T) {
	for _, c := range [][4]float32{{1e-6, 1, 0.02, 0.01}, {-0.003, 20, 0.1, 0.02}, {0.1, 240, 0.3, 0.03}, {-2, 1200, 0.8, 0.04}, {17, 5000, 1.5, 0.05}} {
		m, e := ManningLoss(c[0], c[1], c[2], c[3])
		if e != nil {
			t.Fatal(e)
		}
		n, e := MinorLoss(c[0], c[2], c[3])
		if e != nil {
			t.Fatal(e)
		}
		bigM, e := ManningLoss(float64(c[0]), float64(c[1]), float64(c[2]), float64(c[3]))
		if e != nil {
			t.Fatal(e)
		}
		bigN, e := MinorLoss(float64(c[0]), float64(c[2]), float64(c[3]))
		if e != nil {
			t.Fatal(e)
		}
		for i := 0; i < 2; i++ {
			if math.Abs(float64(m[i])-bigM[i]) > 1e-5*math.Abs(bigM[i]) || math.Abs(float64(n[i])-bigN[i]) > 1e-5*math.Abs(bigN[i]) {
				t.Fatal(c)
			}
		}
	}
}
