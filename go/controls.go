package fluidnetwork

// Cmp is a strict comparison with a limit: Above is value > limit, Below is value < limit.
type Cmp int

// Above and Below are the two strict comparisons.
const (
	Above Cmp = iota
	Below
)

// LinkState is the status (Open) and the setting (finite, not less than 0) of a link.
type LinkState[T Float] struct {
	Open    bool
	Setting T
}

// CommandKind selects what a LinkCommand does: open, close, or set the setting.
type CommandKind int

// The kinds of link command.
const (
	CmdOpen CommandKind = iota
	CmdClose
	CmdSetting
)

// LinkCommand is what a control does to a link. Value is for CmdSetting only.
type LinkCommand[T Float] struct {
	Kind  CommandKind
	Value T
}

// LinkAction is a command for the link number Link.
type LinkAction[T Float] struct {
	Link    int
	Command LinkCommand[T]
}

func (a LinkAction[T]) apply(s *LinkState[T]) {
	if a.Command.Kind == CmdSetting {
		s.Setting = a.Command.Value
	} else {
		s.Open = a.Command.Kind == CmdOpen
	}
}

// ConditionKind selects a condition: pressure head of junction Node, total head
// of node Node, the simulation time (s), the status of Link equal to Open, or
// the setting of Link. The trigger of a simple control is a Condition too.
type ConditionKind int

// The kinds of condition; the Trig names are the kinds a simple trigger uses.
const (
	CondPressure ConditionKind = iota
	CondHead
	CondTime
	CondStatus
	CondSetting
	TrigPressure = CondPressure
	TrigHead     = CondHead
	TrigAtTime   = CondTime
)

// Condition is a comparison of Value with a state. Limits must be finite.
type Condition[T Float] struct {
	Kind  ConditionKind
	Node  int
	Link  int
	Cmp   Cmp
	Value T
	Open  bool
}

// Trigger is the trigger of a simple control. TrigAtTime fires once when the
// time reaches Value (Cmp is not read); the others compare as Cmp says.
type Trigger[T Float] = Condition[T]

// SimpleControl is one action with one trigger.
type SimpleControl[T Float] struct {
	Action  LinkAction[T]
	Trigger Trigger[T]
}

// Join says how a premise joins the premises before it; Or binds tighter than And.
type Join int

// The two joins.
const (
	And Join = iota
	Or
)

// Premise is one premise of a rule. The Join of the first premise has no effect.
type Premise[T Float] struct {
	Join      Join
	Condition Condition[T]
}

// Rule is IF premises THEN actions ELSE actions. A greater Priority wins a
// conflict; HasPriority false is lowest.
type Rule[T Float] struct {
	Premises    []Premise[T]
	ThenActions []LinkAction[T]
	ElseActions []LinkAction[T]
	HasPriority bool
	Priority    uint32
}

// Controls is a checked set of simple controls and rules.
type Controls[T Float] struct {
	junctions []Junction[T]
	fixed     []FixedHead[T]
	links     int
	simple    []SimpleControl[T]
	rules     []Rule[T]
}

// ControlBuffers is the caller storage of Controls.Solve: one state per link,
// work as for GgaSolve, one head per junction, one flow per pipe.
type ControlBuffers[T Float] struct {
	Links []LinkState[T]
	Work  []T
	Heads []T
	Flows []T
}

// NewControls checks and holds controls for a network with links links. It
// returns an InvalidInputError named simple or rules for a link or node that
// does not exist, a pressure on a fixed-head node, a value outside its range,
// or a rule without premises.
func NewControls[T Float](junctions []Junction[T], fixed []FixedHead[T], links int, simple []SimpleControl[T], rules []Rule[T]) (*Controls[T], error) {
	c := &Controls[T]{junctions, fixed, links, simple, rules}
	for _, s := range simple {
		if err := c.checkAction("simple", s.Action); err != nil {
			return nil, err
		} else if err = c.checkCondition("simple", s.Trigger); err != nil {
			return nil, err
		}
	}
	for _, r := range rules {
		if len(r.Premises) == 0 {
			return nil, &InvalidInputError{"rules", "a rule needs a premise"}
		}
		for _, p := range r.Premises {
			if err := c.checkCondition("rules", p.Condition); err != nil {
				return nil, err
			}
		}
		for _, a := range append(append([]LinkAction[T]{}, r.ThenActions...), r.ElseActions...) {
			if err := c.checkAction("rules", a); err != nil {
				return nil, err
			}
		}
	}
	return c, nil
}

func (c *Controls[T]) checkLink(name string, link int) error {
	if link < 0 || link >= c.links {
		return &InvalidInputError{name, "link does not exist"}
	}
	return nil
}

func (c *Controls[T]) checkAction(name string, a LinkAction[T]) error {
	if err := c.checkLink(name, a.Link); err != nil || a.Command.Kind != CmdSetting {
		return err
	}
	return checkNonNegative(name, a.Command.Value)
}

func (c *Controls[T]) checkCondition(name string, d Condition[T]) error {
	if _, ok := c.nodeValue(make([]T, len(c.junctions)), d.Node, d.Kind == CondPressure); !ok && d.Kind <= CondHead {
		return &InvalidInputError{name, "node does not exist, or has no pressure"}
	}
	if d.Kind >= CondStatus {
		if err := c.checkLink(name, d.Link); err != nil || d.Kind == CondStatus {
			return err
		}
	}
	if d.Kind == CondTime && name == "simple" {
		return checkNonNegative(name, d.Value)
	}
	return checkFinite(name, d.Value)
}

func (c *Controls[T]) check(heads []T, time T, links, next []LinkState[T]) error {
	if len(heads) != len(c.junctions) {
		return &InvalidInputError{"heads", "one head per junction is needed"}
	}
	for _, h := range append([]T{time}, heads...) {
		if err := checkFinite("heads", h); err != nil {
			return err
		}
	}
	if len(links) != c.links || (next != nil && len(next) != c.links) {
		return &InvalidInputError{"links", "one state per link is needed"}
	}
	return nil
}

// nodeValue is the pressure head (junctions only) or the total head of a node.
func (c *Controls[T]) nodeValue(heads []T, node int, pressure bool) (T, bool) {
	switch f := node - len(heads); {
	case node < 0:
	case f < 0 && pressure:
		return heads[node] - c.junctions[node].Elevation, true
	case f < 0:
		return heads[node], true
	case f < len(c.fixed) && !pressure:
		return c.fixed[f].Head, true
	}
	return 0, false
}

// holds tells whether the condition d is true for the heads, the time and the link states.
func (c *Controls[T]) holds(d Condition[T], heads []T, time T, links []LinkState[T]) bool {
	v, ok := time, true
	switch d.Kind {
	case CondPressure, CondHead:
		v, ok = c.nodeValue(heads, d.Node, d.Kind == CondPressure)
	case CondStatus:
		return d.Link >= 0 && d.Link < len(links) && links[d.Link].Open == d.Open
	case CondSetting:
		if ok = d.Link >= 0 && d.Link < len(links); ok {
			v = links[d.Link].Setting
		}
	}
	return ok && (d.Cmp == Above && v > d.Value || d.Cmp == Below && v < d.Value)
}

// runSimple applies, per link and in order, the actions whose trigger is active.
func (c *Controls[T]) runSimple(links []LinkState[T], active func(Trigger[T]) bool) bool {
	changed := false
	for k := range links {
		next := links[k]
		for _, s := range c.simple {
			if s.Action.Link == k && active(s.Trigger) {
				s.Action.apply(&next)
			}
		}
		changed = changed || next != links[k]
		links[k] = next
	}
	return changed
}

// ApplyTime applies the time controls of the step at time (s): each with a
// time t such that previous < t <= time, or t <= time for the first step
// (hasPrevious false). It returns whether a link changed, or an
// InvalidInputError for previous, time or a wrong links length.
func (c *Controls[T]) ApplyTime(hasPrevious bool, previous, time T, links []LinkState[T]) (bool, error) {
	if !hasPrevious {
		previous = 0
	}
	if err := checkFinite("previous", previous); err != nil {
		return false, err
	}
	if err := c.check(make([]T, len(c.junctions)), time, links, nil); err != nil {
		return false, err
	}
	return c.runSimple(links, func(t Trigger[T]) bool {
		return t.Kind == TrigAtTime && t.Value <= time && (!hasPrevious || previous < t.Value)
	}), nil
}

// ApplyPressure applies the node controls (pressure and head) for the junction
// heads heads (m). It returns whether a link changed, or an InvalidInputError
// for heads (length, finite) or links (length).
func (c *Controls[T]) ApplyPressure(heads []T, links []LinkState[T]) (bool, error) {
	if err := c.check(heads, 0, links, nil); err != nil {
		return false, err
	}
	return c.runSimple(links, func(t Trigger[T]) bool {
		return t.Kind != TrigAtTime && c.holds(t, heads, 0, links)
	}), nil
}

// chosen returns the THEN or ELSE actions of a rule: an AND of OR groups.
func (c *Controls[T]) chosen(r Rule[T], heads []T, time T, links []LinkState[T]) []LinkAction[T] {
	all, group := true, false
	for i, p := range r.Premises {
		v := c.holds(p.Condition, heads, time, links)
		switch {
		case i == 0:
			group = v
		case p.Join == Or:
			group = group || v
		default:
			all, group = all && group, v
		}
	}
	if all && group {
		return r.ThenActions
	}
	return r.ElseActions
}

// ApplyRules evaluates all rules on the states links, the junction heads heads
// (m) and the time time (s), and writes the new states to next. It returns
// whether a link changed. Every premise reads links, never next. The status and
// the setting of a link are resolved apart, each by the highest priority; on
// equal priority the first rule wins. It returns an InvalidInputError for
// heads, time, links or next.
func (c *Controls[T]) ApplyRules(heads []T, time T, links, next []LinkState[T]) (bool, error) {
	if err := c.check(heads, time, links, append([]LinkState[T]{}, next...)); err != nil {
		return false, err
	}
	copy(next, links)
	rank := func(r Rule[T]) int64 {
		if !r.HasPriority {
			return -1
		}
		return int64(r.Priority)
	}
	picks := make([][]LinkAction[T], len(c.rules))
	for i, r := range c.rules {
		picks[i] = c.chosen(r, heads, time, links)
	}
	for i, r := range c.rules {
		for _, a := range picks[i] {
			beaten := false
			for j, o := range c.rules {
				for _, b := range picks[j] {
					same := a.Link == b.Link && (a.Command.Kind == CmdSetting) == (b.Command.Kind == CmdSetting)
					beaten = beaten || same && (rank(o) > rank(r) || rank(o) == rank(r) && j < i)
				}
			}
			if !beaten {
				a.apply(&next[a.Link])
			}
		}
	}
	changed := false
	for k := range next {
		changed = changed || next[k] != links[k]
	}
	return changed, nil
}

// Solve solves the network, applies the node controls and solves again until
// no link changes. It sets pipes[k].Open from link k before each solve. There
// are at most options.MaxIterations solves. It returns the errors of GgaSolve
// and ApplyPressure, an InvalidInputError for fewer links than pipes, and a
// NoConvergenceError when the controls keep changing a link.
func (c *Controls[T]) Solve(pipes []Pipe[T], loss func(int, T) ([2]T, error), options *Options[T], b ControlBuffers[T]) (Stats[T], error) {
	if len(b.Links) != c.links || len(b.Links) < len(pipes) {
		return Stats[T]{}, &InvalidInputError{"links", "one state per link, and per pipe, is needed"}
	}
	for i := 0; i < options.MaxIterations; i++ {
		for k := range pipes {
			pipes[k].Open = b.Links[k].Open
		}
		net := Network[T]{Junctions: c.junctions, Fixed: c.fixed, Pipes: pipes}
		stats, err := GgaSolve(&net, loss, options, b.Work, b.Heads, b.Flows)
		if err != nil {
			return Stats[T]{}, err
		}
		if changed, err := c.ApplyPressure(b.Heads, b.Links); err != nil || !changed {
			return stats, err
		}
	}
	return Stats[T]{}, &NoConvergenceError{options.MaxIterations}
}
