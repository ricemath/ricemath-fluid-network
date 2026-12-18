package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func TestInpPatternAndCurve(t *testing.T) {
	text := "[patterns]\nP1 1 2 ; c\nP2 9\nP1 3\n[END]\nP1 7"
	out := make([]float64, 3)
	if n, err := InpPatternRead(text, "P1", out); err != nil || n != 3 || out[0] != 1 || out[1] != 2 || out[2] != 3 {
		t.Fatalf("pattern %v %v %v", n, out, err)
	}
	if n, err := InpPatternRead(text, "none", out); err != nil || n != 0 {
		t.Fatalf("absent %v %v", n, err)
	}
	var ie *InvalidInputError
	if _, err := InpPatternRead(text, "P1", make([]float64, 2)); !errors.As(err, &ie) || ie.Name != "out" {
		t.Fatalf("short %v", err)
	}
	var pe *ParseError
	if _, err := InpPatternRead("[PATTERNS]\nP1 x", "P1", out); !errors.As(err, &pe) || pe.Line != 2 {
		t.Fatalf("bad %v", err)
	}
	pts := make([][2]float32, 2)
	if n, err := InpCurveRead("[CURVES]\nC1\t0 30\nC2 1 1\nC1 10 20.5", "C1", pts); err != nil || n != 2 || pts[1] != [2]float32{10, 20.5} {
		t.Fatalf("curve %v %v %v", n, pts, err)
	}
	if _, err := InpCurveRead("[CURVES]\nC1 5", "C1", pts); !errors.As(err, &pe) || pe.Line != 2 {
		t.Fatalf("curve err %v", err)
	}
}

func TestInpPumpAndValve(t *testing.T) {
	text := "[PUMPS]\nA N1 N2 head C1\nB N2 N3 power 7.5 speed 0.8\nC N1 N2 bogus 1"
	a, err := InpPumpRead[float64](text, 0)
	if err != nil || a.ID != "A" || a.Node2 != "N2" || a.Curve != "C1" || !a.HasCurve || a.HasPower || a.Speed != 1 {
		t.Fatalf("pump a %+v %v", a, err)
	}
	b, err := InpPumpRead[float64](text, 1)
	if err != nil || b.Power != 7.5 || !b.HasPower || b.Speed != 0.8 || b.HasCurve {
		t.Fatalf("pump b %+v %v", b, err)
	}
	var pe *ParseError
	if _, err = InpPumpRead[float64](text, 2); !errors.As(err, &pe) || pe.Line != 4 || pe.Reason != "unknown keyword" {
		t.Fatalf("pump c %v", err)
	}
	if p, err := InpPumpRead[float64]("[PUMPS]\nA N1 N2", 1); p != nil || err != nil {
		t.Fatalf("none %v %v", p, err)
	}
}

func TestInpValve(t *testing.T) {
	var pe *ParseError
	vt := "[VALVES]\nV1 A B 300 prv 40\nV2 B C 200 TCV 2.5 0.3\nV3 B C 1 XXX 1"
	v, err := InpValveRead[float64](vt, 1)
	if err != nil || v.Kind != ValveTCV || v.Diameter != 200 || v.Setting != 2.5 || v.MinorLoss != 0.3 {
		t.Fatalf("valve %+v %v", v, err)
	}
	if v, err = InpValveRead[float64](vt, 0); err != nil || v.Kind != ValvePRV || v.MinorLoss != 0 {
		t.Fatalf("valve0 %+v %v", v, err)
	}
	if _, err = InpValveRead[float64](vt, 2); !errors.As(err, &pe) || pe.Line != 4 {
		t.Fatalf("valve2 %v", err)
	}
	if _, err = InpValveRead[float64]("[VALVES]\nV A B 1 PRV", 0); !errors.Is(err, ErrParse) {
		t.Fatalf("short valve %v", err)
	}
}

func TestInpTimes(t *testing.T) {
	text := "[TIMES]\nDuration 24:30:15\nHydraulic Timestep 0:15\nPattern Timestep 2\nQuality Timestep 5 min"
	got, err := InpTimesRead[float64](text)
	if err != nil || got != (InpTimes[float64]{88215, 900, 7200}) {
		t.Fatalf("times %+v %v", got, err)
	}
	if d, _ := InpTimesRead[float64]("[TIMES]\nDuration 2 days"); d.Duration != 172800 || d.HydraulicStep != 3600 {
		t.Fatalf("days %+v", d)
	}
	if m, _ := InpTimesRead[float64]("[TIMES]\nHydraulic Timestep 90 SEC"); m.HydraulicStep != 90 {
		t.Fatalf("sec %+v", m)
	}
	for _, bad := range []string{"[TIMES]\nDuration 2 years", "[TIMES]\nDuration -1"} {
		if _, err := InpTimesRead[float64](bad); !errors.Is(err, ErrParse) {
			t.Fatalf("%q: %v", bad, err)
		}
	}
	if d, err := InpTimesRead[float64](""); err != nil || d.Duration != 0 {
		t.Fatalf("empty %+v %v", d, err)
	}
}

func inpClose(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Abs(b) }

func TestInpUnitConversion(t *testing.T) {
	if InpLengthFactor[float64](MGD) != 0.3048 || InpLengthFactor[float64](CMH) != 1 ||
		InpDiameterFactor[float64](CFS) != 0.0254 || InpDiameterFactor[float64](MLD) != 0.001 {
		t.Fatal("factors")
	}
	tb := InpTables[float64]{
		JunctionIDs: []string{""}, Junctions: []Junction[float64]{{10, 60}},
		ReservoirIDs: []string{""}, Reservoirs: []FixedHead[float64]{{100}},
		TankIDs: []string{""}, Tanks: []Tank[float64]{{1, 2, 0, 4, 10}},
		PipeIDs: []string{""}, Pipes: []Pipe[float64]{{0, 1, 1000, 12, 100, 0.5, true}},
	}
	if err := InpConvertSI(GPM, &tb); err != nil {
		t.Fatal(err)
	}
	p := tb.Pipes[0]
	if !inpClose(tb.Junctions[0].Elevation, 3.048) || !inpClose(tb.Junctions[0].Demand, 60*0.003785411784/60) ||
		!inpClose(tb.Reservoirs[0].Head, 30.48) || !inpClose(tb.Tanks[0].Diameter, 3.048) ||
		!inpClose(p.Length, 304.8) || !inpClose(p.Diameter, 0.3048) || p.Roughness != 100 || p.MinorLoss != 0.5 {
		t.Fatalf("converted %+v", tb)
	}
	over := InpTables[float32]{Reservoirs: []FixedHead[float32]{{math.MaxFloat32}}}
	if err := InpConvertSI(FlowUnits(99), &over); err != nil {
		t.Fatal(err)
	}
	bad := InpTables[float64]{Junctions: []Junction[float64]{{1, 1}}}
	if err := InpConvertSI(FlowUnits(99), &bad); !errors.Is(err, ErrNoValue) {
		t.Fatalf("no value %v", err)
	}
}

const inpNet = "[JUNCTIONS]\nJ1 10.5 3\nJ2 8 0\n[RESERVOIRS]\nR1 50\n[TANKS]\nT1 12 3 1 6 20\n[PIPES]\nP1 R1 J1 1000 12 100 0.25 OPEN\nP2 J1 J2 500.5 8 120 0 CLOSED\nP3 J2 T1 10 6 90\n[OPTIONS]\nUNITS LPS\nHEADLOSS D-W\n[END]\n"

func TestInpWriteRoundTrip(t *testing.T) {
	a, err := inpStorage[float64](inpNet)
	if err != nil {
		t.Fatal(err)
	}
	o, err := InpRead(inpNet, &a)
	if err != nil {
		t.Fatal(err)
	}
	buf := make([]byte, 1024)
	n, err := InpWrite(o, &a, buf)
	if err != nil {
		t.Fatal(err)
	}
	var ie *InvalidInputError
	if _, err = InpWrite(o, &a, make([]byte, 20)); !errors.As(err, &ie) || ie.Name != "out" {
		t.Fatalf("short %v", err)
	}
	text := string(buf[:n])
	b, _ := inpStorage[float64](text)
	o2, err := InpRead(text, &b)
	if err != nil || o2 != o {
		t.Fatalf("reread %v %v %v", o2, o, err)
	}
	if len(b.Pipes) != 3 || b.Pipes[1] != a.Pipes[1] || b.Pipes[2] != a.Pipes[2] || b.Tanks[0] != a.Tanks[0] || b.Junctions[1] != a.Junctions[1] || b.PipeIDs[2] != "P3" {
		t.Fatalf("tables differ %+v %+v", a, b)
	}
	a.Pipes[0].End = 9
	if _, err = InpWrite(o, &a, buf); !errors.As(err, &ie) || ie.Name != "tables" {
		t.Fatalf("index %v", err)
	}
}
