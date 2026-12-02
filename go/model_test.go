package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func modelError(t *testing.T, err error, name, reason string) {
	t.Helper()
	var got *InvalidInputError
	if !errors.As(err, &got) || got.Name != name || (reason != "" && got.Reason != reason) {
		t.Fatalf("want InvalidInput(%s, %s), got %v", name, reason, err)
	}
}

func modelNetwork[T Float]() Network[T] {
	return Network[T]{
		Junctions: []Junction[T]{{Elevation: 10, Demand: 0.01}},
		Fixed:     []FixedHead[T]{{Head: 50}},
		Pipes:     []Pipe[T]{{Start: 1, End: 0, Length: 100, Diameter: 0.2, Roughness: 120, Open: true}},
	}
}

func TestNetworkChecks(t *testing.T) {
	networkChecks[float32](t)
	networkChecks[float64](t)
}

func networkChecks[T Float](t *testing.T) {
	t.Helper()
	net := modelNetwork[T]()
	if net.Nodes() != 2 || net.Check() != nil || (Network[T]{}).Nodes() != 0 {
		t.Fatal("node counts or valid network")
	}
	bad := net
	bad.Junctions = []Junction[T]{{Elevation: T(math.NaN())}}
	bad.Fixed, bad.Pipes = nil, nil
	modelError(t, bad.Check(), "junctions", "")
	bad.Junctions = []Junction[T]{{Demand: T(math.Inf(1))}}
	modelError(t, bad.Check(), "junctions", "")
	bad.Junctions = net.Junctions
	modelError(t, bad.Check(), "fixed", "")
	bad.Fixed = []FixedHead[T]{{Head: T(math.NaN())}}
	modelError(t, bad.Check(), "fixed", "")
	bad.Fixed = net.Fixed
	modelError(t, bad.Check(), "pipes", "")
	for _, change := range []func(*Pipe[T]){
		func(p *Pipe[T]) { p.Start, p.End = 0, 0 },
		func(p *Pipe[T]) { p.End = 2 },
		func(p *Pipe[T]) { p.Start = -1 },
		func(p *Pipe[T]) { p.End = -1 },
		func(p *Pipe[T]) { p.Length = 0 },
		func(p *Pipe[T]) { p.Diameter = -1 },
		func(p *Pipe[T]) { p.MinorLoss = -1 },
		func(p *Pipe[T]) { p.Roughness = T(math.Inf(1)) },
		func(p *Pipe[T]) { p.Length = T(math.NaN()) },
		func(p *Pipe[T]) { p.Diameter = T(math.Inf(1)) },
		func(p *Pipe[T]) { p.MinorLoss = T(math.NaN()) },
	} {
		p := net.Pipes[0]
		change(&p)
		p.Open = false
		bad.Pipes = []Pipe[T]{p}
		modelError(t, bad.Check(), "pipes", "")
	}
	bad = net
	bad.Junctions = []Junction[T]{{Elevation: -10, Demand: -0.01}}
	bad.Pipes = append([]Pipe[T](nil), net.Pipes...)
	bad.Pipes[0].Open = false
	if err := bad.Check(); err != nil {
		t.Fatal(err)
	}
}

func TestCheckSlices(t *testing.T) {
	checkModelSlices[float32](t)
	checkModelSlices[float64](t)
}

func checkModelSlices[T Float](t *testing.T) {
	t.Helper()
	net := modelNetwork[T]()
	if WorkLen(1, 1) != 4 || WorkLen(2, 3) != 12 || WorkLen(0, 0) != 0 {
		t.Fatal("scratch dimensions")
	}
	for _, c := range []struct {
		w, h, q      int
		name, reason string
	}{
		{3, 0, 0, "work", "must hold at least work_len values"},
		{4, 0, 0, "heads", "must hold one value per junction"},
		{4, 2, 1, "heads", "must hold one value per junction"},
		{4, 1, 0, "flows", "must hold one value per pipe"},
		{4, 1, 2, "flows", "must hold one value per pipe"},
	} {
		modelError(t, CheckSlices(&net, make([]T, c.w), make([]T, c.h), make([]T, c.q)), c.name, c.reason)
	}
	for _, size := range []int{4, 5} {
		if err := CheckSlices(&net, make([]T, size), []T{T(math.NaN())}, []T{T(math.Inf(1))}); err != nil {
			t.Fatal(err)
		}
	}
	empty := Network[T]{}
	if err := CheckSlices(&empty, nil, nil, nil); err != nil {
		t.Fatal(err)
	}
}

func TestTankAndOptionsChecks(t *testing.T) {
	tankOptionsChecks[float32](t)
	tankOptionsChecks[float64](t)
}

// Given multiple invalid fields, when checked, then the Rust field order wins.
func TestTankValidationOrder(t *testing.T) {
	tankValidationOrder[float32](t)
	tankValidationOrder[float64](t)
}

func tankValidationOrder[T Float](t *testing.T) {
	t.Helper()
	v := Tank[T]{Elevation: T(math.NaN()), MinLevel: -1, InitLevel: -2, MaxLevel: -3}
	modelError(t, v.Check(), "elevation", "must be finite")
	v.Elevation = 0
	modelError(t, v.Check(), "min_level", "must be finite and not less than 0")
	v.MinLevel = 0
	modelError(t, v.Check(), "init_level", "must not be less than min_level")
	v.InitLevel = 0
	modelError(t, v.Check(), "max_level", "must not be less than init_level")
	v.MaxLevel = 0
	modelError(t, v.Check(), "diameter", "must be finite and greater than 0")
	v.Diameter = 1
	if err := v.Check(); err != nil {
		t.Fatal(err)
	}
}

// Given no junctions, when fixed heads are joined, then model and slices pass.
func TestNetworkFixedOnly(t *testing.T) {
	networkFixedOnly[float32](t)
	networkFixedOnly[float64](t)
}

func networkFixedOnly[T Float](t *testing.T) {
	t.Helper()
	net := modelNetwork[T]()
	net.Junctions = nil
	net.Fixed = []FixedHead[T]{{Head: -10}, {Head: 20}}
	if net.Nodes() != 2 {
		t.Fatal("fixed heads must count as nodes")
	}
	if err := net.Check(); err != nil {
		t.Fatal(err)
	}
	if err := CheckSlices(&net, make([]T, WorkLen(0, 1)), nil, make([]T, 1)); err != nil {
		t.Fatal(err)
	}
	modelError(t, CheckSlices(&net, make([]T, 2), make([]T, 2), make([]T, 1)),
		"heads", "must hold one value per junction")
}

func tankOptionsChecks[T Float](t *testing.T) {
	t.Helper()
	good := Tank[T]{Elevation: 30, InitLevel: 2, MinLevel: 0.5, MaxLevel: 5, Diameter: 10}
	if err := good.Check(); err != nil {
		t.Fatal(err)
	}
	for _, c := range []struct {
		name   string
		change func(*Tank[T])
	}{
		{"init_level", func(v *Tank[T]) { v.InitLevel = 0.1 }},
		{"max_level", func(v *Tank[T]) { v.MaxLevel = 1 }},
		{"min_level", func(v *Tank[T]) { v.MinLevel = -1 }},
		{"diameter", func(v *Tank[T]) { v.Diameter = 0 }},
		{"elevation", func(v *Tank[T]) { v.Elevation = T(math.NaN()) }},
		{"min_level", func(v *Tank[T]) { v.MinLevel = T(math.Inf(1)) }},
		{"init_level", func(v *Tank[T]) { v.InitLevel = T(math.NaN()) }},
		{"max_level", func(v *Tank[T]) { v.MaxLevel = T(math.NaN()) }},
		{"diameter", func(v *Tank[T]) { v.Diameter = T(math.Inf(1)) }},
	} {
		v := good
		c.change(&v)
		modelError(t, v.Check(), c.name, "")
	}
	bad := Tank[T]{Elevation: T(math.NaN()), MinLevel: -1, Diameter: 0}
	modelError(t, bad.Check(), "elevation", "")
	bad.Elevation = 0
	modelError(t, bad.Check(), "min_level", "")
	if err := (Tank[T]{Elevation: -10, Diameter: 1}).Check(); err != nil {
		t.Fatal(err)
	}
	o := OptionsStandard[T]()
	want := T(math.Sqrt(math.Ldexp(1, -52)))
	if is32[T]() {
		want = T(math.Sqrt(math.Ldexp(1, -23)))
	}
	if o.MaxIterations != 100 || o.Tolerance != want || o.Check() != nil {
		t.Fatalf("standard options: %+v", o)
	}
	o.MaxIterations = 0
	modelError(t, o.Check(), "options", "")
	o.MaxIterations = -1
	modelError(t, o.Check(), "options", "")
	for _, v := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
		modelError(t, (Options[T]{Tolerance: v, MaxIterations: 1}).Check(), "options", "")
	}
	s := Stats[T]{Iterations: 2, Change: o.Tolerance}
	if s.Iterations != 2 || s.Change != want {
		t.Fatal("stats fields")
	}
}
