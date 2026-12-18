package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func TestInpPatternCurvePumpValve(t *testing.T) {
	var pe *ParseError
	var ie *InvalidInputError
	text := "[patterns]\nP1 1 2 ; c\nP2 9\nP1 3\n[END]\nP1 7"
	out := make([]float64, 3)
	if n, err := InpPatternRead(text, "P1", out); err != nil || n != 3 || out[2] != 3 {
		t.Fatalf("pattern %v %v %v", n, out, err)
	}
	if n, err := InpPatternRead(text, "none", out); err != nil || n != 0 {
		t.Fatalf("absent %v %v", n, err)
	}
	if _, err := InpPatternRead(text, "P1", out[:2]); !errors.As(err, &ie) || ie.Name != "out" {
		t.Fatalf("short %v", err)
	}
	if _, err := InpPatternRead("[PATTERNS]\nP1 x", "P1", out); !errors.As(err, &pe) || pe.Line != 2 {
		t.Fatalf("bad %v", err)
	}
	pts := make([][2]float32, 2)
	if n, err := InpCurveRead("[CURVES]\nC1\t0 30\nC2 1 1\nC1 10 20.5", "C1", pts); err != nil || n != 2 || pts[1] != [2]float32{10, 20.5} {
		t.Fatalf("curve %v %v %v", n, pts, err)
	}
	if _, err := InpCurveRead("[CURVES]\nC1 5", "C1", pts); !errors.As(err, &pe) {
		t.Fatalf("curve err %v", err)
	}
}

func TestInpPumpValve(t *testing.T) {
	var pe *ParseError
	pt := "[PUMPS]\nA N1 N2 head C1\nB N2 N3 power 7.5 speed 0.8\nC N1 N2 bogus 1"
	if a, err := InpPumpRead[float64](pt, 0); err != nil || a.ID != "A" || a.Curve != "C1" || !a.HasCurve || a.HasPower || a.Speed != 1 {
		t.Fatalf("pump a %+v %v", a, err)
	}
	if b, err := InpPumpRead[float64](pt, 1); err != nil || b.Power != 7.5 || !b.HasPower || b.Speed != 0.8 {
		t.Fatalf("pump b %+v %v", b, err)
	}
	if _, err := InpPumpRead[float64](pt, 2); !errors.As(err, &pe) || pe.Line != 4 {
		t.Fatalf("pump c %v", err)
	}
	if p, err := InpPumpRead[float64]("[PUMPS]\nA N1 N2", 1); p != nil || err != nil {
		t.Fatalf("none %v %v", p, err)
	}
}

func TestInpValve(t *testing.T) {
	var pe *ParseError
	vt := "[VALVES]\nV1 A B 300 prv 40\nV2 B C 200 TCV 2.5 0.3\nV3 B C 1 XXX 1"
	if v, err := InpValveRead[float64](vt, 1); err != nil || v.Kind != ValveTCV || v.Diameter != 200 || v.MinorLoss != 0.3 {
		t.Fatalf("valve %+v %v", v, err)
	}
	if v, err := InpValveRead[float64](vt, 0); err != nil || v.Kind != ValvePRV || v.MinorLoss != 0 {
		t.Fatalf("valve0 %+v %v", v, err)
	}
	if _, err := InpValveRead[float64](vt, 2); !errors.As(err, &pe) || pe.Line != 4 {
		t.Fatalf("valve2 %v", err)
	}
}

func TestInpTimes(t *testing.T) {
	text := "[TIMES]\nDuration 24:30:15\nHydraulic Timestep 0:15\nPattern Timestep 2\nQuality Timestep 5 min"
	if got, err := InpTimesRead[float64](text); err != nil || got != (InpTimes[float64]{88215, 900, 7200}) {
		t.Fatalf("times %+v %v", got, err)
	}
	if d, derr := InpTimesRead[float64]("[TIMES]\nDuration 2 days"); derr != nil || d.Duration != 172800 || d.HydraulicStep != 3600 {
		t.Fatalf("days %+v %v", d, derr)
	}
	for _, bad := range []string{"[TIMES]\nDuration 2 years", "[TIMES]\nDuration -1"} {
		if _, err := InpTimesRead[float64](bad); !errors.Is(err, ErrParse) {
			t.Fatalf("%q: %v", bad, err)
		}
	}
}

func TestInpUnitConversion(t *testing.T) {
	if InpLengthFactor[float64](MGD) != 0.3048 || InpLengthFactor[float64](CMH) != 1 ||
		InpDiameterFactor[float64](CFS) != 0.0254 || InpDiameterFactor[float64](MLD) != 0.001 {
		t.Fatal("factors")
	}
	tb := InpTables[float64]{
		Junctions: []Junction[float64]{{10, 60}}, Reservoirs: []FixedHead[float64]{{100}},
		Tanks: []Tank[float64]{{1, 2, 0, 4, 10}}, Pipes: []Pipe[float64]{{0, 1, 1000, 12, 100, 0.5, true}},
	}
	if err := InpConvertSI(GPM, &tb); err != nil {
		t.Fatal(err)
	}
	near := func(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Abs(b) }
	p := tb.Pipes[0]
	if !near(tb.Junctions[0].Elevation, 3.048) || !near(tb.Junctions[0].Demand, 0.003785411784) ||
		!near(tb.Reservoirs[0].Head, 30.48) || !near(tb.Tanks[0].Diameter, 3.048) ||
		!near(p.Length, 304.8) || !near(p.Diameter, 0.3048) || p.Roughness != 100 {
		t.Fatalf("converted %+v", tb)
	}
	over := InpTables[float64]{Junctions: []Junction[float64]{{1, 1}}}
	if err := InpConvertSI(FlowUnits(99), &over); !errors.Is(err, ErrNoValue) {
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
	b, err := inpStorage[float64](string(buf[:n]))
	if err != nil {
		t.Fatal(err)
	}
	o2, err := InpRead(string(buf[:n]), &b)
	if err != nil || o2 != o || len(b.Pipes) != 3 || b.Pipes[1] != a.Pipes[1] || b.Tanks[0] != a.Tanks[0] || b.PipeIDs[2] != "P3" {
		t.Fatalf("reread %v %v %v", o2, o, err)
	}
	a.Pipes[0].End = 9
	if _, err = InpWrite(o, &a, buf); !errors.As(err, &ie) || ie.Name != "tables" {
		t.Fatalf("index %v", err)
	}
}
