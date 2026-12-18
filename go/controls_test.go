package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

// Expected values follow the control semantics, as in tests/controls.rs.

type (
	ls = LinkState[float64]
	la = LinkAction[float64]
	pm = Premise[float64]
	sc = SimpleControl[float64]
	tg = Trigger[float64]
	rl = Rule[float64]
)

var (
	ctlJ  = []Junction[float64]{{Elevation: 10, Demand: 0.01}}
	ctlF  = []FixedHead[float64]{{Head: 50}}
	ctlOn = ls{Open: true, Setting: 1}
)

func act(link int, k CommandKind, v float64) la { return la{link, LinkCommand[float64]{k, v}} }

func when(j Join, v float64) pm {
	return pm{j, Condition[float64]{Kind: CondTime, Cmp: Above, Value: v}}
}

func mustControls(t *testing.T, links int, simple []sc, rules []rl) *Controls[float64] {
	t.Helper()
	c, err := NewControls(ctlJ, ctlF, links, simple, rules)
	if err != nil {
		t.Fatal(err)
	}
	return c
}

func ctlSolve(t *testing.T, simple []sc) (gotLinks []ls, gotFlows []float64, err error) {
	c := mustControls(t, 2, simple, nil)
	p := Pipe[float64]{Start: 1, End: 0, Length: 100, Diameter: 0.3, Roughness: 100, Open: true}
	pipes, links, flows := []Pipe[float64]{p, p}, []ls{ctlOn, ctlOn}, make([]float64, 2)
	o := OptionsStandard[float64]()
	_, err = c.Solve(pipes, func(_ int, q float64) ([2]float64, error) { return [2]float64{q, 1}, nil }, &o,
		ControlBuffers[float64]{links, make([]float64, WorkLen(1, 2)), make([]float64, 1), flows})
	return links, flows, err
}

func TestControlsPressureLimitDecidesLinkStatus(t *testing.T) {
	for _, c := range []struct {
		limit, q1 float64
		open      bool
	}{{20, 0, false}, {100, 0.005, true}} {
		links, flows, err := ctlSolve(t, []sc{{act(1, CmdClose, 0), tg{Kind: TrigPressure, Cmp: Above, Value: c.limit}}})
		if err != nil || links[1].Open != c.open || math.Abs(flows[1]-c.q1) > 1e-9 {
			t.Fatal(links, flows, err)
		}
	}
}

func TestControlsLaterControlWinsAndRepeatChangesNothing(t *testing.T) {
	c := mustControls(t, 1, []sc{
		{act(0, CmdSetting, 2), tg{Kind: TrigPressure, Cmp: Above, Value: 0}},
		{act(0, CmdSetting, 3), tg{Kind: TrigPressure, Cmp: Below, Value: 100}},
	}, nil)
	links := []ls{ctlOn}
	if ch, err := c.ApplyPressure([]float64{50}, links); err != nil || !ch || links[0].Setting != 3 {
		t.Fatal(ch, err, links)
	}
	if ch, err := c.ApplyPressure([]float64{50}, links); err != nil || ch {
		t.Fatal(ch, err)
	}
}

func TestControlsKeepSwitchingReturnNoConvergence(t *testing.T) {
	head := func(cmp Cmp) tg { return tg{Kind: TrigHead, Cmp: cmp, Value: 49.992} }
	_, _, err := ctlSolve(t, []sc{{act(1, CmdClose, 0), head(Above)}, {act(1, CmdOpen, 0), head(Below)}})
	if !errors.Is(err, ErrNoConvergence) {
		t.Fatal(err)
	}
}

func TestControlsTimeActsAtItsStepNotBefore(t *testing.T) {
	at := tg{Kind: TrigAtTime, Value: 7200}
	c := mustControls(t, 1, []sc{{act(0, CmdClose, 0), at}, {act(0, CmdSetting, 0.5), at}}, nil)
	links := []ls{ctlOn}
	step := func(has bool, prev, now float64) bool {
		ch, err := c.ApplyTime(has, prev, now, links)
		if err != nil {
			t.Fatal(err)
		}
		return ch
	}
	if step(false, 0, 0) || step(true, 0, 3600) || links[0] != ctlOn || !step(true, 3600, 7200) || links[0] != (ls{false, 0.5}) {
		t.Fatal(links)
	}
	links[0] = ctlOn
	if step(true, 7200, 10800) {
		t.Fatal("fired twice")
	}
}

func ctlRule(p []pm, then, els []la, prio int) rl {
	return rl{p, then, els, prio >= 0, uint32(max(prio, 0) & 0xffff)}
}

func ctlRun(t *testing.T, rules []rl, time float64, links ls) ls {
	next := []ls{ctlOn}
	if _, err := mustControls(t, 1, nil, rules).ApplyRules([]float64{50}, time, []ls{links}, next); err != nil {
		t.Fatal(err)
	}
	return next[0]
}

func TestControlsPriorityElseAndOrSemantics(t *testing.T) {
	p, low, high := []pm{when(And, 0)}, []la{act(0, CmdSetting, 2)}, []la{act(0, CmdSetting, 4)}
	for i, c := range [][3]int{{1, 5, 4}, {-1, 0, 4}, {5, 1, 2}, {1, 1, 2}} {
		if got := ctlRun(t, []rl{ctlRule(p, low, nil, c[0]), ctlRule(p, high, nil, c[1])}, 1, ctlOn).Setting; got != float64(c[2]) {
			t.Fatal(i, got)
		}
	}
	els := []rl{ctlRule([]pm{when(And, 100)}, []la{act(0, CmdClose, 0)}, []la{act(0, CmdSetting, 0.25)}, -1)}
	if ctlRun(t, els, 100, ctlOn) != (ls{true, 0.25}) || ctlRun(t, els, 101, ctlOn) != (ls{false, 1}) {
		t.Fatal("else or then branch")
	}
	or := []rl{ctlRule([]pm{when(And, 0), when(Or, 100), when(And, 100)}, []la{act(0, CmdClose, 0)}, nil, -1)}
	if !ctlRun(t, or, 1, ctlOn).Open {
		t.Fatal("(true OR false) AND false must be false")
	}
}

func TestControlsPremisesReadTheOldState(t *testing.T) {
	cond := func(c Condition[float64]) pm { return pm{And, c} }
	p := []pm{
		cond(Condition[float64]{Kind: CondStatus, Link: 0, Open: true}),
		cond(Condition[float64]{Kind: CondSetting, Link: 0, Cmp: Below, Value: 2}),
		cond(Condition[float64]{Kind: CondHead, Node: 1, Cmp: Above, Value: 49}),
		cond(Condition[float64]{Kind: CondPressure, Node: 0, Cmp: Below, Value: 41}),
	}
	rules := []rl{ctlRule(p, []la{act(0, CmdClose, 0)}, []la{act(0, CmdOpen, 0)}, -1)}
	if ctlRun(t, rules, 0, ctlOn).Open || !ctlRun(t, rules, 0, ls{false, 1}).Open {
		t.Fatal("wrong status")
	}
}

func TestControlsBadInputIsAnInvalidInputError(t *testing.T) {
	open := []la{act(0, CmdOpen, 0)}
	cond := func(k ConditionKind, n int) []pm { return []pm{{And, Condition[float64]{Kind: k, Node: n}}} }
	bad := []la{act(1, CmdOpen, 0)}
	for _, s := range [][]sc{
		{{act(3, CmdOpen, 0), tg{Kind: TrigAtTime}}},
		{{open[0], tg{Kind: TrigPressure, Node: 9, Cmp: Above, Value: 1}}},
		{{act(0, CmdSetting, math.NaN()), tg{Kind: TrigAtTime}}},
	} {
		if _, err := NewControls(ctlJ, ctlF, 1, s, nil); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	for _, r := range []rl{
		ctlRule([]pm{when(And, 0)}, bad, nil, -1), ctlRule([]pm{when(And, 0)}, open, bad, -1),
		ctlRule(cond(CondHead, 2), open, nil, -1), ctlRule(cond(CondPressure, 1), open, nil, -1), ctlRule(nil, open, nil, -1),
	} {
		if _, err := NewControls(ctlJ, ctlF, 1, nil, []rl{r}); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	c := mustControls(t, 1, nil, nil)
	two, one := []ls{ctlOn, ctlOn}, []ls{ctlOn}
	_, e1 := c.ApplyPressure([]float64{1}, two)
	_, e2 := c.ApplyPressure(nil, one)
	_, e3 := c.ApplyTime(false, 0, math.NaN(), one)
	_, e4 := c.ApplyRules([]float64{1}, 0, one, two)
	for _, e := range []error{e1, e2, e3, e4} {
		if !errors.Is(e, ErrInvalidInput) {
			t.Fatal(e)
		}
	}
}
