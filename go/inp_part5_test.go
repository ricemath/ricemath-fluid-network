package fluidnetwork

import (
	"reflect"
	"testing"
)

func inpStorage[T Float](text string) (InpTables[T], error) {
	c, err := InpCounts(text)
	if err != nil {
		return InpTables[T]{}, err
	}
	return InpTables[T]{JunctionIDs: make([]string, c.Junctions), Junctions: make([]Junction[T], c.Junctions), ReservoirIDs: make([]string, c.Reservoirs), Reservoirs: make([]FixedHead[T], c.Reservoirs), TankIDs: make([]string, c.Tanks), Tanks: make([]Tank[T], c.Tanks), PipeIDs: make([]string, c.Pipes), Pipes: make([]Pipe[T], c.Pipes)}, nil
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
	case 3, 4, 5, 6, 7:
		v := t.Tanks[i]
		return []T{v.Elevation, v.InitLevel, v.MinLevel, v.MaxLevel, v.Diameter}[kind-3], nil
	case 15:
		return T(o.Units), nil
	case 16:
		return T(o.Headloss), nil
	default:
		v := t.Pipes[i]
		open := T(0)
		if v.Open {
			open = 1
		}
		return []T{T(v.Start), T(v.End), v.Length, v.Diameter, v.Roughness, v.MinorLoss, open}[kind-8], nil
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

func TestInpReadWrongSliceLengths(t *testing.T) {
	text := "[JUNCTIONS]\nj 1\n[RESERVOIRS]\nr 2\n[TANKS]\nt 1 2 0 3 4\n[PIPES]\np j r 1 2 3"
	for i := 0; i < 8; i++ {
		tables, err := inpStorage[float64](text)
		if err != nil {
			t.Fatal(err)
		}
		reflect.ValueOf(&tables).Elem().Field(i).SetZero()
		_, err = InpRead(text, &tables)
		if !errorMatches("InvalidInput:tables", err) {
			t.Fatal(i, err)
		}
	}
}
