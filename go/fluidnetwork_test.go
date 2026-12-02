package fluidnetwork

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-network-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
	module, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(module) != "module github.com/ricemath/ricemath-fluid-network-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err, sentinel error
		target        any
		text          string
	}{
		{&InvalidInputError{"q", "must be finite"}, ErrInvalidInput, new(*InvalidInputError), "invalid input q: must be finite"},
		{&SingularError{3}, ErrSingular, new(*SingularError), "singular: junction 3 has no path to a fixed-head node"},
		{&NoConvergenceError{7}, ErrNoConvergence, new(*NoConvergenceError), "no convergence after 7 iterations"},
		{&NoValueError{"overflow"}, ErrNoValue, new(*NoValueError), "no value: overflow"},
		{&ParseError{9, "bad number"}, ErrParse, new(*ParseError), "parse error at line 9: bad number"},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			if tc.err.Error() != tc.text {
				t.Fatalf("unexpected text: %s", tc.err)
			}
			wrapped := fmt.Errorf("context: %w", tc.err)
			for _, other := range cases {
				if errors.Is(wrapped, other.sentinel) != errors.Is(tc.sentinel, other.sentinel) {
					t.Fatalf("wrong sentinel match: %v", other.sentinel)
				}
			}
			if !errors.As(wrapped, tc.target) || !reflect.DeepEqual(reflect.ValueOf(tc.target).Elem().Interface(), tc.err) {
				t.Fatal("typed error fields lost")
			}
		})
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function,args,error,o,scale,k,x,mono,group", ",")
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", name))
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != 1432 || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: unexpected rows or columns", name)
		}
		for i, column := range columns {
			if table.Col(column) != i {
				t.Fatal("column lookup failed")
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
	path := filepath.Join(t.TempDir(), "bad.tsv")
	for _, data := range []string{"# comment\na\tb\n1\n", "a\tb\n1\t2\t3\n", "", "# no header\n"} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted malformed table")
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field string
		value float64
	}{{"1.25", 1.25}, {"nan", math.NaN()}, {"inf", math.Inf(1)}, {"-inf", math.Inf(-1)}} {
		value, ok, err := fixture.Float(tc.field)
		if err != nil || !ok || !(value == tc.value || math.IsNaN(value) && math.IsNaN(tc.value)) {
			t.Fatalf("Float(%q): %v %v %v", tc.field, value, ok, err)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing value not recognized")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted bad number")
	}
	values, err := fixture.Floats("1,2", ",")
	if err != nil || !reflect.DeepEqual(values, []float64{1, 2}) {
		t.Fatal("list parsing failed")
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list not recognized")
	}
	if _, err := fixture.Floats("1,bad", ","); err == nil {
		t.Fatal("accepted bad list")
	}
	if _, err := fixture.Floats("1,-", ","); err == nil {
		t.Fatal("accepted missing list element")
	}
}
