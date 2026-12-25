package fluidnetwork

import (
	"go/ast"
	"go/parser"
	"go/token"
	"regexp"
	"strings"
	"testing"
)

// camel turns a snake_case function name into the exported Go name.
func camel(s string) string {
	var b strings.Builder
	for _, p := range strings.Split(s, "_") {
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

// TestUncertainRemainingListIsEmpty makes the list again: each function with a _u or _propagate form in the
// C header must have both exported forms in this package, and no file of the package may import cgo.
func TestUncertainRemainingListIsEmpty(t *testing.T) {
	header := string(repoFile(t, "capi/include/ricemath_fluid_network_uncertain.h"))
	re := regexp.MustCompile(`rm_fluid_?network_([a-z0-9_]+?)(?:_f32)?_(u|propagate)\(`)
	want := map[string]bool{}
	for _, m := range re.FindAllStringSubmatch(header, -1) {
		want[camel(m[1])+map[string]string{"u": "U", "propagate": "Propagate"}[m[2]]] = true
	}
	if len(want) < 40 {
		t.Fatalf("header list too short: %d", len(want))
	}
	fset := token.NewFileSet()
	pkgs, err := parser.ParseDir(fset, ".", nil, parser.SkipObjectResolution)
	if err != nil {
		t.Fatal(err)
	}
	have := map[string]bool{}
	for _, p := range pkgs {
		for name, f := range p.Files {
			if strings.HasSuffix(name, "_test.go") {
				continue
			}
			for _, imp := range f.Imports {
				if imp.Path.Value == `"C"` {
					t.Errorf("%s imports cgo", name)
				}
			}
			for _, d := range f.Decls {
				if fd, ok := d.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Name.IsExported() {
					have[fd.Name.Name] = true
				}
			}
		}
	}
	var missing []string
	for n := range want {
		if !have[n] {
			missing = append(missing, n)
		}
	}
	if len(missing) > 0 {
		t.Fatalf("Go forms missing: %v", missing)
	}
}

// TestUncertainExclusionsHaveReason pins the functions that have no form: the Rust core and the C header
// have no uncertain form of pump_gain and pump_flow_at_head, so Go has none (a form would have no rule to match).
func TestUncertainExclusionsHaveReason(t *testing.T) {
	header := string(repoFile(t, "capi/include/ricemath_fluid_network_uncertain.h"))
	for _, n := range []string{"pump_gain", "pump_flow_at_head"} {
		if strings.Contains(header, n) {
			t.Errorf("%s now has a C form: write the Go form", n)
		}
	}
}
