package fluidnetwork

// Uncertain forms of the friction functions: Reynolds number, the Darcy friction
// factor, Colebrook-White, Churchill, Haaland and the Darcy-Weisbach loss.
// The derivatives and the seam rules are those of the Rust core.

import "math"

var (
	reNames    = []string{"re", "rel_roughness"}
	reLo       = []float64{0, 0}
	reCbLo     = []float64{4000, 0}
	reynNames  = []string{"q", "diameter", "viscosity"}
	reynLo     = []float64{noLimit, 0, 0}
	lossNames  = []string{"q", "length", "diameter", "roughness", "viscosity"}
	lossLo     = []float64{noLimit, 0, 0, 0, 0}
	frictKnots = [2]float64{2000, 4000}
)

// fd is a friction factor with its derivatives by re and by rel.
type fd struct{ f, re, rel, rere, rerel float64 }

func (a fd) finite() (fd, bool) {
	for _, v := range []float64{a.f, a.re, a.rel, a.rere, a.rerel} {
		if notFinite(v) {
			return fd{}, false
		}
	}
	return a, true
}

func swameeFd(re, rel float64) fd {
	n1 := 2.583 * math.Pow(re, -1.9)
	y := rel/3.7 + 5.74*math.Pow(re, -0.9)
	lg10 := math.Log(y) / math.Ln10
	q := lg10 * lg10 * lg10 * y * math.Ln10
	qy := 3*lg10*lg10 + lg10*lg10*lg10*math.Ln10
	yRe, yRel := -2*n1, 1/3.7
	n1Re := -1.9 * n1 / re
	return fd{
		f:     0.25 / (lg10 * lg10),
		re:    n1 / q,
		rel:   -0.5 * yRel / q,
		rere:  n1Re/q - n1*qy*yRe/(q*q),
		rerel: -n1 * qy * yRel / (q * q),
	}
}

func hermiteFd(re, rel float64) fd {
	t := swameeFd(4000, rel)
	f0, m0, f1, m1 := 0.032, -0.032, t.f, t.re*2000
	x := (re - 2000) / 2000
	x2, x3 := x*x, x*x*x
	m1Rel := t.rerel * 2000
	return fd{
		f: (2*x3-3*x2+1)*f0 + (x3-2*x2+x)*m0 + (3*x2-2*x3)*f1 + (x3-x2)*m1,
		re: ((6*x2-6*x)*f0 + (3*x2-4*x+1)*m0 + (6*x-6*x2)*f1 +
			(3*x2-2*x)*m1) / 2000,
		rel: (3*x2-2*x3)*t.rel + (x3-x2)*m1Rel,
		rere: ((12*x-6)*f0 + (6*x-4)*m0 + (6-12*x)*f1 +
			(6*x-2)*m1) / 4.0e6,
		rerel: ((6*x-6*x2)*t.rel + (3*x2-2*x)*m1Rel) / 2000,
	}
}

// coleFd is the implicit derivative of y + a ln(rel/3.7 + 2.51 y / re) = 0 with f = 1 / y^2.
func coleFd(re, rel float64) (fd, bool) {
	a, c, k := 2/math.Ln10, 2.51, 1/3.7
	y := 1 / math.Sqrt(swameeFd(re, rel).f)
	for range 80 {
		w := rel*k + c*y/re
		if !(w > 0) {
			return fd{}, false
		}
		step := (y + a*math.Log(w)) / (1 + a*c/(re*w))
		y -= step
		if math.Abs(step) <= 1e-15*math.Abs(y) {
			break
		}
	}
	z := rel*k + c*y/re
	if !(z > 0 && y > 0) {
		return fd{}, false
	}
	re2, re3, re4 := re*re, re*re*re, re*re*re*re
	gy, gre, gk := 1+a*c/(re*z), -a*c*y/(re2*z), a*k/z
	yRe, yK := -gre/gy, -gk/gy
	gyY := -a * c * c / (re2 * z * z)
	gyRe := -a*c/(re2*z) + a*c*c*y/(re3*z*z)
	gyK := -a * c * k / (re * z * z)
	greY := -a*c/(re2*z) + a*c*c*y/(re3*z*z)
	greRe := 2*a*c*y/(re3*z) - a*c*c*y*y/(re4*z*z)
	greK := a * c * y * k / (re2 * z * z)
	dgreRe, dgyRe := greRe+greY*yRe, gyRe+gyY*yRe
	dgreK, dgyK := greK+greY*yK, gyK+gyY*yK
	yRere := -(dgreRe*gy - gre*dgyRe) / (gy * gy)
	yRek := -(dgreK*gy - gre*dgyK) / (gy * gy)
	y2, y3, y4 := y*y, y*y*y, y*y*y*y
	return fd{
		f:     1 / y2,
		re:    -2 * yRe / y3,
		rel:   -2 * yK / y3,
		rere:  6*yRe*yRe/y4 - 2*yRere/y3,
		rerel: 6*yK*yRe/y4 - 2*yRek/y3,
	}.finite()
}

// frictionSide is region kind (0 laminar, 1 transition, 2 turbulent) of the scheme at re.
func frictionSide(cw bool, kind int, re, rel float64) (fd, bool) {
	switch {
	case kind == 0:
		return fd{f: 64 / re, re: -64 / (re * re), rere: 128 / (re * re * re)}.finite()
	case kind == 1 && !cw:
		return hermiteFd(re, rel).finite()
	case kind == 1:
		t, ok := coleFd(4000, rel)
		if !ok {
			return fd{}, false
		}
		s := (t.f - 0.032) / 2000
		return fd{f: 0.032 + s*(re-2000), re: s, rel: t.rel * (re - 2000) / 2000, rerel: t.rel / 2000}.finite()
	case !cw:
		return swameeFd(re, rel).finite()
	}
	return coleFd(re, rel)
}

// frictionSides holds the nominal side first, then the sides across the seams in
// the window, and the largest steps of f and of 2 f + re f' across those seams.
type frictionSides struct {
	fds    [3]fd
	n      int
	df, dg float64
}

func makeFrictionSides(cw bool, re, rel, lo, hi float64) (frictionSides, bool) {
	kind := 1
	if re <= frictKnots[0] {
		kind = 0
	} else if re >= frictKnots[1] {
		kind = 2
	}
	first, ok := frictionSide(cw, kind, re, rel)
	if !ok {
		return frictionSides{}, false
	}
	out := frictionSides{fds: [3]fd{first, first, first}, n: 1}
	var present [3]bool
	for i, seam := range frictKnots {
		if lo > seam || seam > hi {
			continue
		}
		a, okA := frictionSide(cw, i, seam, rel)
		b, okB := frictionSide(cw, i+1, seam, rel)
		if !okA || !okB {
			return frictionSides{}, false
		}
		out.df = math.Max(out.df, math.Abs(a.f-b.f))
		out.dg = math.Max(out.dg, math.Abs((2*a.f+seam*a.re)-(2*b.f+seam*b.re)))
		present[i], present[i+1] = true, true
	}
	for k := 0; k < 3; k++ {
		if k == kind || !present[k] {
			continue
		}
		side, ok := frictionSide(cw, k, re, rel)
		if !ok {
			return frictionSides{}, false
		}
		out.fds[out.n] = side
		out.n++
	}
	return out, true
}

func neighbourUnavailable[T Float](input string) Propagated[T] {
	return unavailable[T]("the slope of a neighboring side is not finite at this point", input)
}

func frictionCore[T Float](plain T, x, sd []T, corr [][]T, cw, full bool) (Propagated[T], error) {
	s, err := makeSpecs(reNames, x, sd, reLo)
	if err != nil {
		return Propagated[T]{}, err
	}
	r, err := makeCorr(corr, 2)
	if err != nil {
		return Propagated[T]{}, err
	}
	re, rel, ure := s[0].x, s[1].x, s[0].u
	sides, ok := makeFrictionSides(cw, re, rel, re-2*ure, re+2*ure)
	if !ok {
		return singleOutput(neighbourUnavailable[T]("re"))
	}
	g := make([][]float64, sides.n)
	for i := range g {
		g[i] = []float64{sides.fds[i].re, sides.fds[i].rel}
	}
	return singleOutput(combine(plain, s, r, g, sides.df, "re", full))
}

func reynoldsCore[T Float](plain T, x, sd []T, corr [][]T, full bool) (Propagated[T], error) {
	s, err := makeSpecs(reynNames, x, sd, reynLo)
	if err != nil {
		return Propagated[T]{}, err
	}
	r, err := makeCorr(corr, 3)
	if err != nil {
		return Propagated[T]{}, err
	}
	q, d, nu := s[0].x, s[1].x, s[2].x
	re := float64(plain)
	c4 := 4 / (math.Pi * d * nu)
	uq := s[0].u
	sg := math.NaN()
	switch {
	case q > 0, q == 0 && uq > 0:
		sg = 1
	case q < 0:
		sg = -1
	}
	g := []float64{sg * c4, -re / d, -re / nu}
	sides := [][]float64{g}
	if uq > 0 && math.Abs(q) <= 2*uq {
		sides = append(sides, []float64{-g[0], g[1], g[2]})
	}
	return singleOutput(combine(plain, s, r, sides, 0, "q", full))
}

// upperLimit adds the near_limit warning when input i plus 2 standard deviations passes hi.
func upperLimit[T Float](p *Propagated[T], s []spec, i int, hi float64) {
	sp := s[i]
	if p.Warning == nil && sp.u > 0 && sp.x+2*sp.u > hi {
		p.Warning = nearLimit(sp.name)
	}
}

func explicitCore[T Float](plain T, x, sd []T, corr [][]T, haaland, full bool) (Propagated[T], error) {
	s, err := makeSpecs(reNames, x, sd, reLo)
	if err != nil {
		return Propagated[T]{}, err
	}
	r, err := makeCorr(corr, 2)
	if err != nil {
		return Propagated[T]{}, err
	}
	re, rel := s[0].x, s[1].x
	g := make([]float64, 2)
	if haaland {
		rr := rel / 3.7
		zz := math.Pow(rr, 1.11) + 6.9/re
		t := -1.8 * math.Log(zz) / math.Ln10
		zRel := 0.0
		if rr > 0 {
			zRel = 1.11 * math.Pow(rr, 0.11) / 3.7
		}
		for i, z := range []float64{-6.9 / (re * re), zRel} {
			g[i] = -2 / (t * t * t) * (-1.8 * z / (zz * math.Ln10))
		}
	} else {
		f := float64(plain)
		w := math.Pow(7/re, 0.9) + 0.27*rel
		wx := []float64{-0.9 * math.Pow(7/re, 0.9) / re, 0.27}
		ll := -math.Log(w)
		sgn := 1.0
		if ll < 0 {
			sgn = -1
		}
		a := 2.457 * math.Abs(ll)
		b := 37530 / re
		bx := []float64{-b / re, 0}
		p := math.Pow(a, 16) + math.Pow(b, 16)
		u := 12 * math.Log(8/re)
		v := -1.5 * math.Log(p)
		wu := 1 / (1 + math.Exp(v-u))
		for i := range g {
			ax := 2.457 * sgn * (-wx[i] / w)
			px := 16 * (math.Pow(a, 15)*ax + math.Pow(b, 15)*bx[i]) / p
			ux := 0.0
			if i == 0 {
				ux = -12 / re
			}
			g[i] = f / 12 * (wu*ux - (1-wu)*1.5*px)
		}
	}
	out, err := singleOutput(combine(plain, s, r, [][]float64{g}, 0, "re", full))
	if err != nil {
		return out, err
	}
	upperLimit(&out, s, 1, 1)
	return out, nil
}

func colebrookCore[T Float](plain [2]T, x, sd []T, corr [][]T, full bool) ([2]Propagated[T], error) {
	s, err := makeSpecs(reNames, x, sd, reCbLo)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	r, err := makeCorr(corr, 2)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	fdv, ok := coleFd(s[0].x, s[1].x)
	if !ok {
		u := neighbourUnavailable[T]("re")
		return pairOutputs(u, u)
	}
	a := combine(plain[0], s, r, [][]float64{{fdv.re, fdv.rel}}, 0, "re", full)
	b := combine(plain[1], s, r, [][]float64{{fdv.rere, fdv.rerel}}, 0, "re", full)
	for _, o := range []*Propagated[T]{&a, &b} {
		if o.Err == nil {
			upperLimit(o, s, 1, 1)
		}
	}
	return pairOutputs(a, b)
}

// lossPipeState is the state of a pipe at the nominal point, for lossGradients.
type lossPipeState struct {
	q, aq, sg, length, d, re, w float64
	dre, dk                     []float64
}

func lossGradients(fds *[3]fd, p *lossPipeState) (hg, gg [3][]float64) {
	for k, f := range fds {
		fx := make([]float64, 5)
		for i := range fx {
			fx[i] = f.re*p.dre[i] + f.rel*p.dk[i]
		}
		big := 2*f.f + p.re*f.re
		h := p.w * p.sg * f.f * p.q * p.q
		h1 := p.w * p.aq * big
		hg[k], gg[k] = make([]float64, 5), make([]float64, 5)
		for i := range fx {
			switch i {
			case 0:
				hg[k][i] = h1
				gg[k][i] = p.w*p.sg*big + p.w*p.aq*p.dre[0]*(3*f.re+p.re*f.rere)
			case 1:
				hg[k][i] = h / p.length
				gg[k][i] = h1 / p.length
			default:
				hg[k][i] = p.w * p.sg * p.q * p.q * fx[i]
				if i == 2 {
					hg[k][i] += -5 * h / p.d
				}
				dg := 2*fx[i] + p.dre[i]*f.re + p.re*(f.rere*p.dre[i]+f.rerel*p.dk[i])
				gg[k][i] = p.w * p.aq * dg
				if i == 2 {
					gg[k][i] -= 5 * h1 / p.d
				}
			}
		}
	}
	return hg, gg
}

func lossCore[T Float](plain [2]T, x, sd []T, corr [][]T, cw, full bool) ([2]Propagated[T], error) {
	s, err := makeSpecs(lossNames, x, sd, lossLo)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	r, err := makeCorr(corr, 5)
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	q, length, d, eps, nu := s[0].x, s[1].x, s[2].x, s[3].x, s[4].x
	c4 := 4 / (math.Pi * d * nu)
	aq, re, rel := math.Abs(q), c4*math.Abs(q), eps/d
	sg := 0.0
	if q > 0 {
		sg = 1
	} else if q < 0 {
		sg = -1
	}
	dre := []float64{sg * c4, 0, -re / d, 0, -re / nu}
	dk := []float64{0, 0, -rel / d, 1 / d, 0}
	ure := math.Sqrt(variance(dre, s, r))
	uq := s[0].u
	w := 8 / (gravity * math.Pi * math.Pi) * length / math.Pow(d, 5)
	loRe := math.Max(re-2*ure, 0)
	hiRe := re + 2*ure
	if q == 0 {
		if uq > 0 && hiRe >= frictKnots[0] {
			u := neighbourUnavailable[T]("q")
			return pairOutputs(u, u)
		}
		g0 := float64(plain[1])
		hg := []float64{g0, 0, 0, 0, 0}
		gg := []float64{0, g0 / length, -4 * g0 / d, 0, g0 / nu}
		a := combine(plain[0], s, r, [][]float64{hg}, 0, "q", full)
		b := combine(plain[1], s, r, [][]float64{gg}, 0, "q", full)
		return pairOutputs(a, b)
	}
	sides, ok := makeFrictionSides(cw, re, rel, loRe, hiRe)
	if !ok {
		u := neighbourUnavailable[T]("q")
		return pairOutputs(u, u)
	}
	hgs, ggs := lossGradients(&sides.fds, &lossPipeState{q: q, aq: aq, sg: sg, length: length, d: d, re: re, w: w, dre: dre, dk: dk})
	a := combine(plain[0], s, r, hgs[:sides.n], w*q*q*sides.df, "q", full)
	b := combine(plain[1], s, r, ggs[:sides.n], w*aq*sides.dg, "q", full)
	return pairOutputs(a, b)
}

// ReynoldsU is Reynolds with a Measured for each input.
func ReynoldsU[T Float](q, diameter, viscosity Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(q, diameter, viscosity)
	plain, err := Reynolds(x[0], x[1], x[2])
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := reynoldsCore(plain, x, sd, nil, false)
	return p.Uncertain(), err
}

// ReynoldsPropagate gives the full gradient; corr nil means identity.
func ReynoldsPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(3, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	plain, err := Reynolds(x[0], x[1], x[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	return reynoldsCore(plain, x, stdDev, corr, true)
}

// DarcyFrictionFactorU is DarcyFrictionFactor with a Measured for each input.
func DarcyFrictionFactorU[T Float](re, relRoughness Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(re, relRoughness)
	plain, err := DarcyFrictionFactor(x[0], x[1])
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := frictionCore(plain, x, sd, nil, false, false)
	return p.Uncertain(), err
}

// DarcyFrictionFactorPropagate gives the full gradient; corr nil means identity.
func DarcyFrictionFactorPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(2, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	plain, err := DarcyFrictionFactor(x[0], x[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return frictionCore(plain, x, stdDev, corr, false, true)
}

// ColebrookFrictionFactorU is ColebrookFrictionFactor with a Measured for each input.
func ColebrookFrictionFactorU[T Float](re, relRoughness Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(re, relRoughness)
	plain, err := ColebrookFrictionFactor(x[0], x[1])
	if err != nil {
		return [2]Uncertain[T]{}, err
	}
	return uncertainPair(colebrookCore(plain, x, sd, nil, false))
}

// ColebrookFrictionFactorPropagate gives the full gradients; corr nil means identity.
func ColebrookFrictionFactorPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(2, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	plain, err := ColebrookFrictionFactor(x[0], x[1])
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	return colebrookCore(plain, x, stdDev, corr, true)
}

// ChurchillFrictionFactorU is ChurchillFrictionFactor with a Measured for each input.
func ChurchillFrictionFactorU[T Float](re, relRoughness Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(re, relRoughness)
	plain, err := ChurchillFrictionFactor(x[0], x[1])
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := explicitCore(plain, x, sd, nil, false, false)
	return p.Uncertain(), err
}

// ChurchillFrictionFactorPropagate gives the full gradient; corr nil means identity.
func ChurchillFrictionFactorPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(2, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	plain, err := ChurchillFrictionFactor(x[0], x[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return explicitCore(plain, x, stdDev, corr, false, true)
}

// HaalandFrictionFactorU is HaalandFrictionFactor with a Measured for each input.
func HaalandFrictionFactorU[T Float](re, relRoughness Measured[T]) (Uncertain[T], error) {
	x, sd := fromMeasured(re, relRoughness)
	plain, err := HaalandFrictionFactor(x[0], x[1])
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := explicitCore(plain, x, sd, nil, true, false)
	return p.Uncertain(), err
}

// HaalandFrictionFactorPropagate gives the full gradient; corr nil means identity.
func HaalandFrictionFactorPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := lawInputs(2, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	plain, err := HaalandFrictionFactor(x[0], x[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return explicitCore(plain, x, stdDev, corr, true, true)
}

// DarcyWeisbachLossU is DarcyWeisbachLoss with a Measured for each input.
func DarcyWeisbachLossU[T Float](q, length, diameter, roughness, viscosity Measured[T]) ([2]Uncertain[T], error) {
	x, sd := fromMeasured(q, length, diameter, roughness, viscosity)
	plain, err := DarcyWeisbachLoss(x[0], x[1], x[2], x[3], x[4])
	if err != nil {
		return [2]Uncertain[T]{}, err
	}
	return uncertainPair(lossCore(plain, x, sd, nil, false, false))
}

// DarcyWeisbachLossPropagate gives the full gradients; corr nil means identity.
func DarcyWeisbachLossPropagate[T Float](x, stdDev []T, corr [][]T) ([2]Propagated[T], error) {
	if err := lawInputs(5, x, stdDev); err != nil {
		return [2]Propagated[T]{}, err
	}
	plain, err := DarcyWeisbachLoss(x[0], x[1], x[2], x[3], x[4])
	if err != nil {
		return [2]Propagated[T]{}, err
	}
	return lossCore(plain, x, stdDev, corr, false, true)
}
