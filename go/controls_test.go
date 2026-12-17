package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

// Expected values follow the control semantics, as in tests/controls.rs.

var (
	ctlJ  = []Junction[float64]{{Elevation: 10, Demand: 0.01}}
	ctlF  = []FixedHead[float64]{{Head: 50}}
	ctlOn = LinkState[float64]{Open: true, Setting: 1}
)

func ctlPipe() Pipe[float64] {
	return Pipe[float64]{Start: 1, End: 0, Length: 100, Diameter: 0.3, Roughness: 100, Open: true}
}

func ctlAct(link int, k CommandKind, v float64) LinkAction[float64] {
	return LinkAction[float64]{link, LinkCommand[float64]{k, v}}
}

func ctlWhen(j Join, v float64) Premise[float64] {
	return Premise[float64]{j, Condition[float64]{Kind: CondTime, Cmp: Above, Value: v}}
}

func ctlSolve(t *testing.T, simple []SimpleControl[float64]) ([]LinkState[float64], []float64, error) {
	t.Helper()
	c, err := NewControls(ctlJ, ctlF, 2, simple, nil)
	if err != nil {
		t.Fatal(err)
	}
	pipes := []Pipe[float64]{ctlPipe(), ctlPipe()}
	links := []LinkState[float64]{ctlOn, ctlOn}
	flows := make([]float64, 2)
	o := OptionsStandard[float64]()
	_, err = c.Solve(pipes, func(_ int, q float64) ([2]float64, error) { return [2]float64{q, 1}, nil }, &o,
		ControlBuffers[float64]{links, make([]float64, WorkLen(1, 2)), make([]float64, 1), flows})
	if err == nil && pipes[1].Open != links[1].Open {
		t.Fatal("pipe status differs from link status")
	}
	return links, flows, err
}

func pressureControl(cmp Cmp, v float64) []SimpleControl[float64] {
	return []SimpleControl[float64]{{ctlAct(1, CmdClose, 0), Trigger[float64]{Kind: TrigPressure, Cmp: cmp, Value: v}}}
}

func TestControlsPressureAboveLimitClosesLink(t *testing.T) {
	links, flows, err := ctlSolve(t, pressureControl(Above, 20))
	if err != nil || links[1].Open || flows[1] != 0 || math.Abs(flows[0]-0.01) > 1e-9 {
		t.Fatal(links, flows, err)
	}
}

func TestControlsPressureBelowLimitLeavesLinkOpen(t *testing.T) {
	links, flows, err := ctlSolve(t, pressureControl(Above, 100))
	if err != nil || !links[1].Open || math.Abs(flows[1]-0.005) > 1e-9 {
		t.Fatal(links, flows, err)
	}
}

func TestControlsLaterControlWinsAndRepeatChangesNothing(t *testing.T) {
	simple := []SimpleControl[float64]{
		{ctlAct(0, CmdSetting, 2), Trigger[float64]{Kind: TrigPressure, Cmp: Above, Value: 0}},
		{ctlAct(0, CmdSetting, 3), Trigger[float64]{Kind: TrigPressure, Cmp: Below, Value: 100}},
	}
	c, err := NewControls(ctlJ, ctlF, 1, simple, nil)
	if err != nil {
		t.Fatal(err)
	}
	links := []LinkState[float64]{ctlOn}
	if ch, err := c.ApplyPressure([]float64{50}, links); err != nil || !ch || links[0].Setting != 3 {
		t.Fatal(ch, err, links)
	}
	if ch, err := c.ApplyPressure([]float64{50}, links); err != nil || ch {
		t.Fatal(ch, err)
	}
}

func TestControlsKeepSwitchingReturnNoConvergence(t *testing.T) {
	trig := func(cmp Cmp) Trigger[float64] { return Trigger[float64]{Kind: TrigHead, Cmp: cmp, Value: 49.992} }
	simple := []SimpleControl[float64]{
		{ctlAct(1, CmdClose, 0), trig(Above)},
		{ctlAct(1, CmdOpen, 0), trig(Below)},
	}
	_, _, err := ctlSolve(t, simple)
	if !errors.Is(err, ErrNoConvergence) {
		t.Fatal(err)
	}
}

func TestControlsTimeActsAtItsStepNotBefore(t *testing.T) {
	simple := []SimpleControl[float64]{
		{ctlAct(0, CmdClose, 0), Trigger[float64]{Kind: TrigAtTime, Value: 7200}},
		{ctlAct(0, CmdSetting, 0.5), Trigger[float64]{Kind: TrigAtTime, Value: 7200}},
	}
	c, err := NewControls(ctlJ, ctlF, 1, simple, nil)
	if err != nil {
		t.Fatal(err)
	}
	links := []LinkState[float64]{ctlOn}
	step := func(has bool, prev, now float64) bool {
		ch, err := c.ApplyTime(has, prev, now, links)
		if err != nil {
			t.Fatal(err)
		}
		return ch
	}
	if step(false, 0, 0) || step(true, 0, 3600) || links[0] != ctlOn {
		t.Fatal("early change", links)
	}
	if !step(true, 3600, 7200) || links[0] != (LinkState[float64]{false, 0.5}) {
		t.Fatal(links)
	}
	links[0] = ctlOn
	if step(true, 7200, 10800) {
		t.Fatal("fired twice")
	}
}

func ctlRun(t *testing.T, rules []Rule[float64], time float64, links LinkState[float64]) LinkState[float64] {
	t.Helper()
	c, err := NewControls(ctlJ, ctlF, 1, nil, rules)
	if err != nil {
		t.Fatal(err)
	}
	next := []LinkState[float64]{ctlOn}
	if _, err := c.ApplyRules([]float64{50}, time, []LinkState[float64]{links}, next); err != nil {
		t.Fatal(err)
	}
	return next[0]
}

func ctlRule(p []Premise[float64], then, els []LinkAction[float64], prio int) Rule[float64] {
	return Rule[float64]{p, then, els, prio >= 0, uint32(max(prio, 0)) % 1000}
}

func TestControlsHigherPriorityRuleSetsTheLink(t *testing.T) {
	p := []Premise[float64]{ctlWhen(And, 0)}
	low := []LinkAction[float64]{ctlAct(0, CmdSetting, 2)}
	high := []LinkAction[float64]{ctlAct(0, CmdSetting, 4)}
	for _, ab := range [][2]int{{1, 5}, {-1, 0}} {
		rules := []Rule[float64]{ctlRule(p, low, nil, ab[0]), ctlRule(p, high, nil, ab[1])}
		if got := ctlRun(t, rules, 1, ctlOn).Setting; got != 4 {
			t.Fatal(got)
		}
		rules[0], rules[1] = rules[1], rules[0]
		if got := ctlRun(t, rules, 1, ctlOn).Setting; got != 4 {
			t.Fatal(got)
		}
	}
	rules := []Rule[float64]{ctlRule(p, low, nil, 1), ctlRule(p, high, nil, 1)}
	if got := ctlRun(t, rules, 1, ctlOn).Setting; got != 2 {
		t.Fatal("equal priority: first rule must win", got)
	}
}

func TestControlsElseActionAppliesWhenConditionFalse(t *testing.T) {
	p := []Premise[float64]{ctlWhen(And, 100)}
	rules := []Rule[float64]{ctlRule(p, []LinkAction[float64]{ctlAct(0, CmdClose, 0)}, []LinkAction[float64]{ctlAct(0, CmdSetting, 0.25)}, -1)}
	if got := ctlRun(t, rules, 100, ctlOn); got != (LinkState[float64]{true, 0.25}) {
		t.Fatal(got)
	}
	if got := ctlRun(t, rules, 101, ctlOn); got != (LinkState[float64]{false, 1}) {
		t.Fatal(got)
	}
}

func TestControlsOrBindsTighterThanAnd(t *testing.T) {
	p := []Premise[float64]{ctlWhen(And, 0), ctlWhen(Or, 100), ctlWhen(And, 100)}
	rules := []Rule[float64]{ctlRule(p, []LinkAction[float64]{ctlAct(0, CmdClose, 0)}, nil, -1)}
	if !ctlRun(t, rules, 1, ctlOn).Open {
		t.Fatal("(true OR false) AND false must be false")
	}
}

func TestControlsPremisesReadTheOldState(t *testing.T) {
	pm := func(c Condition[float64]) Premise[float64] { return Premise[float64]{And, c} }
	p := []Premise[float64]{
		pm(Condition[float64]{Kind: CondStatus, Link: 0, Open: true}),
		pm(Condition[float64]{Kind: CondSetting, Link: 0, Cmp: Below, Value: 2}),
		pm(Condition[float64]{Kind: CondHead, Node: 1, Cmp: Above, Value: 49}),
		pm(Condition[float64]{Kind: CondPressure, Node: 0, Cmp: Below, Value: 41}),
	}
	rules := []Rule[float64]{ctlRule(p, []LinkAction[float64]{ctlAct(0, CmdClose, 0)}, []LinkAction[float64]{ctlAct(0, CmdOpen, 0)}, -1)}
	if ctlRun(t, rules, 0, ctlOn).Open {
		t.Fatal("expected closed")
	}
	if !ctlRun(t, rules, 0, LinkState[float64]{false, 1}).Open {
		t.Fatal("expected open")
	}
}

func TestControlsUnknownLinkOrNodeIsAnError(t *testing.T) {
	badLink := []SimpleControl[float64]{{ctlAct(3, CmdOpen, 0), Trigger[float64]{Kind: TrigAtTime}}}
	badNode := []SimpleControl[float64]{{ctlAct(0, CmdOpen, 0), Trigger[float64]{Kind: TrigPressure, Node: 9, Cmp: Above, Value: 1}}}
	for _, s := range [][]SimpleControl[float64]{badLink, badNode} {
		_, err := NewControls(ctlJ, ctlF, 1, s, nil)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != "simple" {
			t.Fatal(err)
		}
	}
	p := []Premise[float64]{ctlWhen(And, 0)}
	bad := []LinkAction[float64]{ctlAct(1, CmdOpen, 0)}
	ok := []LinkAction[float64]{ctlAct(0, CmdOpen, 0)}
	node := []Premise[float64]{{And, Condition[float64]{Kind: CondHead, Node: 2}}}
	fixedP := []Premise[float64]{{And, Condition[float64]{Kind: CondPressure, Node: 1}}}
	for _, r := range []Rule[float64]{
		ctlRule(p, bad, nil, -1), ctlRule(p, ok, bad, -1), ctlRule(node, ok, nil, -1),
		ctlRule(fixedP, ok, nil, -1), ctlRule(nil, ok, nil, -1),
	} {
		_, err := NewControls(ctlJ, ctlF, 1, nil, []Rule[float64]{r})
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != "rules" {
			t.Fatal(err)
		}
	}
}

func TestControlsWrongLengthsAndValuesAreErrors(t *testing.T) {
	c, err := NewControls(ctlJ, ctlF, 1, nil, nil)
	if err != nil {
		t.Fatal(err)
	}
	two := []LinkState[float64]{ctlOn, ctlOn}
	one := []LinkState[float64]{ctlOn}
	_, e1 := c.ApplyPressure([]float64{1}, two)
	_, e2 := c.ApplyPressure(nil, one)
	_, e3 := c.ApplyTime(false, 0, math.NaN(), one)
	_, e4 := c.ApplyRules([]float64{1}, 0, one, two)
	nan := []SimpleControl[float64]{{ctlAct(0, CmdSetting, math.NaN()), Trigger[float64]{Kind: TrigAtTime}}}
	_, e5 := NewControls(ctlJ, ctlF, 1, nan, nil)
	for _, e := range []error{e1, e2, e3, e4, e5} {
		if !errors.Is(e, ErrInvalidInput) {
			t.Fatal(e)
		}
	}
}
