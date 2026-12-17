package fluidnetwork

// Cmp is the strict comparison of a value with a limit.
type Cmp int

const (
	// Above means the value is greater than the limit.
	Above Cmp = iota
	// Below means the value is less than the limit.
	Below
)

func cmpHolds[T Float](c Cmp, value, limit T) bool {
	if c == Above {
		return value > limit
	}
	return value < limit
}

// LinkState is the status (Open) and the setting of a link. The setting is
// finite, not less than 0, and has the unit of the caller.
type LinkState[T Float] struct {
	Open    bool
	Setting T
}

// CommandKind selects what a LinkCommand does.
type CommandKind int

const (
	// CmdOpen opens the link; the setting stays.
	CmdOpen CommandKind = iota
	// CmdClose closes the link; the setting stays.
	CmdClose
	// CmdSetting sets the setting; the status stays.
	CmdSetting
)

// LinkCommand is what a control does to a link. Value is used by CmdSetting
// only (finite, not less than 0).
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
	switch a.Command.Kind {
	case CmdOpen:
		s.Open = true
	case CmdClose:
		s.Open = false
	case CmdSetting:
		s.Setting = a.Command.Value
	}
}

// competes reports whether both act on the same property of the same link.
func (a LinkAction[T]) competes(b LinkAction[T]) bool {
	return a.Link == b.Link && (a.Command.Kind == CmdSetting) == (b.Command.Kind == CmdSetting)
}

// TriggerKind selects the trigger of a simple control.
type TriggerKind int

const (
	// TrigPressure is the pressure head (m) of junction Node against Value.
	TrigPressure TriggerKind = iota
	// TrigHead is the total head (m) of any node Node against Value.
	TrigHead
	// TrigAtTime is the simulation time reaches Value (s, not less than 0).
	TrigAtTime
)

// Trigger is the trigger of a simple control.
type Trigger[T Float] struct {
	Kind  TriggerKind
	Node  int
	Cmp   Cmp
	Value T
}

// SimpleControl is one action with one trigger.
type SimpleControl[T Float] struct {
	Action  LinkAction[T]
	Trigger Trigger[T]
}

// ConditionKind selects the condition of a rule premise.
type ConditionKind int

const (
	// CondPressure is pressure head (m) of junction Node.
	CondPressure ConditionKind = iota
	// CondHead is total head (m) of any node Node.
	CondHead
	// CondTime is the simulation time (s).
	CondTime
	// CondStatus is the status of link Link equals Open.
	CondStatus
	// CondSetting is the setting of link Link.
	CondSetting
)

// Condition is the condition of a rule premise. Limits must be finite.
type Condition[T Float] struct {
	Kind  ConditionKind
	Node  int
	Link  int
	Cmp   Cmp
	Value T
	Open  bool
}

// Join says how a premise joins the premises before it; Or binds tighter than And.
type Join int

const (
	// And is logical and.
	And Join = iota
	// Or is logical or.
	Or
)

// Premise is one premise of a rule. The Join of the first premise has no effect.
type Premise[T Float] struct {
	Join      Join
	Condition Condition[T]
}

// Rule is IF premises THEN actions ELSE actions, with a priority. A greater
// Priority wins a conflict; HasPriority false is lowest.
type Rule[T Float] struct {
	Premises    []Premise[T]
	ThenActions []LinkAction[T]
	ElseActions []LinkAction[T]
	HasPriority bool
	Priority    uint32
}

// higherThan reports whether the priority of r is greater than that of o.
func (r Rule[T]) higherThan(o Rule[T]) bool {
	if r.HasPriority != o.HasPriority {
		return r.HasPriority
	}
	return r.HasPriority && r.Priority > o.Priority
}

func (r Rule[T]) samePriority(o Rule[T]) bool {
	return r.HasPriority == o.HasPriority && (!r.HasPriority || r.Priority == o.Priority)
}

// Controls is a checked set of simple controls and rules.
type Controls[T Float] struct {
	junctions []Junction[T]
	fixed     []FixedHead[T]
	links     int
	simple    []SimpleControl[T]
	rules     []Rule[T]
}

// ControlBuffers is the caller storage of Controls.Solve: one state per link
// (in and out), work as for GgaSolve, one head per junction, one flow per pipe.
type ControlBuffers[T Float] struct {
	Links []LinkState[T]
	Work  []T
	Heads []T
	Flows []T
}

// NewControls checks and holds controls for a network with links links.
// Elevations and fixed heads are in m and finite. It returns an
// InvalidInputError named simple or rules for a link or node that does not
// exist, a pressure on a fixed-head node, a value outside its range, or a rule
// without premises.
func NewControls[T Float](junctions []Junction[T], fixed []FixedHead[T], links int, simple []SimpleControl[T], rules []Rule[T]) (*Controls[T], error) {
	c := &Controls[T]{junctions, fixed, links, simple, rules}
	for _, s := range simple {
		if err := c.checkAction("simple", s.Action); err != nil {
			return nil, err
		}
		var err error
		switch s.Trigger.Kind {
		case TrigPressure:
			err = c.checkNode("simple", s.Trigger.Node, len(junctions), s.Trigger.Value)
		case TrigHead:
			err = c.checkNode("simple", s.Trigger.Node, len(junctions)+len(fixed), s.Trigger.Value)
		case TrigAtTime:
			err = checkNonNegative("simple", s.Trigger.Value)
		}
		if err != nil {
			return nil, err
		}
	}
	for _, r := range rules {
		if len(r.Premises) == 0 {
			return nil, &InvalidInputError{"rules", "a rule needs a premise"}
		}
		for _, p := range r.Premises {
			if err := c.checkCondition(p.Condition); err != nil {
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
	if link >= 0 && link < c.links {
		return nil
	}
	return &InvalidInputError{name, "link does not exist"}
}

func (c *Controls[T]) checkNode(name string, node, nodes int, v T) error {
	if node < 0 || node >= nodes {
		return &InvalidInputError{name, "node does not exist, or has no pressure"}
	}
	return checkFinite(name, v)
}

func (c *Controls[T]) checkAction(name string, a LinkAction[T]) error {
	if err := c.checkLink(name, a.Link); err != nil {
		return err
	}
	if a.Command.Kind == CmdSetting {
		return checkNonNegative(name, a.Command.Value)
	}
	return nil
}

func (c *Controls[T]) checkCondition(d Condition[T]) error {
	nj := len(c.junctions)
	switch d.Kind {
	case CondPressure:
		return c.checkNode("rules", d.Node, nj, d.Value)
	case CondHead:
		return c.checkNode("rules", d.Node, nj+len(c.fixed), d.Value)
	case CondTime:
		return checkFinite("rules", d.Value)
	case CondStatus:
		return c.checkLink("rules", d.Link)
	case CondSetting:
		if err := c.checkLink("rules", d.Link); err != nil {
			return err
		}
		return checkFinite("rules", d.Value)
	}
	return nil
}

func (c *Controls[T]) checkHeads(heads []T) error {
	if len(heads) != len(c.junctions) {
		return &InvalidInputError{"heads", "one head per junction is needed"}
	}
	for _, h := range heads {
		if err := checkFinite("heads", h); err != nil {
			return err
		}
	}
	return nil
}

func (c *Controls[T]) checkLinks(name string, n int) error {
	if n == c.links {
		return nil
	}
	return &InvalidInputError{name, "one state per link is needed"}
}

func (c *Controls[T]) totalHead(heads []T, node int) (T, bool) {
	if node < 0 {
		return 0, false
	}
	if node < len(heads) {
		return heads[node], true
	}
	if f := node - len(heads); f < len(c.fixed) {
		return c.fixed[f].Head, true
	}
	return 0, false
}

func (c *Controls[T]) pressureHolds(heads []T, node int, cmp Cmp, limit T) bool {
	if node < 0 || node >= len(heads) || node >= len(c.junctions) {
		return false
	}
	return cmpHolds(cmp, heads[node]-c.junctions[node].Elevation, limit)
}

func (c *Controls[T]) headHolds(heads []T, node int, cmp Cmp, limit T) bool {
	h, ok := c.totalHead(heads, node)
	return ok && cmpHolds(cmp, h, limit)
}

// runSimple runs the simple controls that active selects, in list order; it
// returns true on a change.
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
// (hasPrevious false). It returns whether a link changed. Call it before the
// solve of each step. It returns an InvalidInputError for previous, time or a
// wrong links length.
func (c *Controls[T]) ApplyTime(hasPrevious bool, previous, time T, links []LinkState[T]) (bool, error) {
	if hasPrevious {
		if err := checkFinite("previous", previous); err != nil {
			return false, err
		}
	}
	if err := checkFinite("time", time); err != nil {
		return false, err
	}
	if err := c.checkLinks("links", len(links)); err != nil {
		return false, err
	}
	return c.runSimple(links, func(t Trigger[T]) bool {
		return t.Kind == TrigAtTime && t.Value <= time && (!hasPrevious || previous < t.Value)
	}), nil
}

// ApplyPressure applies the node controls (pressure and head) for the junction
// heads heads (m). It returns whether a link changed. It returns an
// InvalidInputError for heads (length, finite) or links (length).
func (c *Controls[T]) ApplyPressure(heads []T, links []LinkState[T]) (bool, error) {
	if err := c.checkHeads(heads); err != nil {
		return false, err
	}
	if err := c.checkLinks("links", len(links)); err != nil {
		return false, err
	}
	return c.runSimple(links, func(t Trigger[T]) bool {
		switch t.Kind {
		case TrigPressure:
			return c.pressureHolds(heads, t.Node, t.Cmp, t.Value)
		case TrigHead:
			return c.headHolds(heads, t.Node, t.Cmp, t.Value)
		case TrigAtTime:
		}
		return false
	}), nil
}

func (c *Controls[T]) holds(d Condition[T], heads []T, time T, links []LinkState[T]) bool {
	switch d.Kind {
	case CondPressure:
		return c.pressureHolds(heads, d.Node, d.Cmp, d.Value)
	case CondHead:
		return c.headHolds(heads, d.Node, d.Cmp, d.Value)
	case CondTime:
		return cmpHolds(d.Cmp, time, d.Value)
	case CondStatus:
		return d.Link >= 0 && d.Link < len(links) && links[d.Link].Open == d.Open
	case CondSetting:
		return d.Link >= 0 && d.Link < len(links) && cmpHolds(d.Cmp, links[d.Link].Setting, d.Value)
	}
	return false
}

// chosen returns the THEN or ELSE actions of a rule.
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
			all = all && group
			group = v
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
	if err := c.checkHeads(heads); err != nil {
		return false, err
	}
	if err := checkFinite("time", time); err != nil {
		return false, err
	}
	if err := c.checkLinks("links", len(links)); err != nil {
		return false, err
	}
	if err := c.checkLinks("next", len(next)); err != nil {
		return false, err
	}
	copy(next, links)
	for i, r := range c.rules {
		for _, a := range c.chosen(r, heads, time, links) {
			beaten := false
			for j, o := range c.rules {
				if wins := o.higherThan(r) || (o.samePriority(r) && j < i); !wins {
					continue
				}
				for _, b := range c.chosen(o, heads, time, links) {
					if b.competes(a) {
						beaten = true
					}
				}
			}
			if !beaten && a.Link >= 0 && a.Link < len(next) {
				a.apply(&next[a.Link])
			}
		}
	}
	for k := range next {
		if next[k] != links[k] {
			return true, nil
		}
	}
	return false, nil
}

// Solve solves the network, applies the node controls and solves again until
// no link changes. It sets pipes[k].Open from link k before each solve.
// Settings are not written to the pipes. There are at most
// options.MaxIterations solves. It returns the errors of GgaSolve and
// ApplyPressure, an InvalidInputError for fewer links than pipes, and a
// NoConvergenceError when the controls keep changing a link.
func (c *Controls[T]) Solve(pipes []Pipe[T], loss func(int, T) ([2]T, error), options *Options[T], b ControlBuffers[T]) (Stats[T], error) {
	if err := c.checkLinks("links", len(b.Links)); err != nil {
		return Stats[T]{}, err
	}
	if len(b.Links) < len(pipes) {
		return Stats[T]{}, &InvalidInputError{"links", "one state per pipe is needed"}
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
		changed, err := c.ApplyPressure(b.Heads, b.Links)
		if err != nil {
			return Stats[T]{}, err
		}
		if !changed {
			return stats, nil
		}
	}
	return Stats[T]{}, &NoConvergenceError{options.MaxIterations}
}
