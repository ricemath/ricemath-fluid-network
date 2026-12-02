package fluidnetwork

import (
	"errors"
	"math"
	"testing"
)

func TestLdltSolveSolvesASymmetricPositiveDefiniteSystem(t *testing.T) {
	// A = [[4, 2, 0], [2, 5, 1], [0, 1, 3]], x = [1, -2, 3], b = A x.
	a, b := []float64{4, 2, 0, 2, 5, 1, 0, 1, 3}, []float64{0, -5, 7}
	if err := LdltSolve(a, b); err != nil {
		t.Fatal(err)
	}
	for i, want := range []float64{1, -2, 3} {
		if math.Abs(b[i]-want) > 1e-14 {
			t.Fatalf("f64 %v", b)
		}
	}
	a32, b32 := []float32{4, 2, 0, 2, 5, 1, 0, 1, 3}, []float32{0, -5, 7}
	if err := LdltSolve(a32, b32); err != nil {
		t.Fatal(err)
	}
	for i, want := range []float64{1, -2, 3} {
		if math.Abs(float64(b32[i])-want) > 1e-5 {
			t.Fatalf("f32 %v", b32)
		}
	}
}

func TestLdltSolveReadsOnlyTheLowerTriangle(t *testing.T) {
	a, b := []float64{2, 99, 1, 2}, []float64{3, 3}
	if err := LdltSolve(a, b); err != nil || math.Abs(b[0]-1) > 1e-15 || math.Abs(b[1]-1) > 1e-15 {
		t.Fatal(err, b)
	}
}

func TestLdltSolveReportsTheFailedPivot(t *testing.T) {
	var s *SingularError
	if err := LdltSolve([]float64{1, 1, 1, 1}, []float64{1, 1}); !errors.As(err, &s) || s.Junction != 1 {
		t.Fatal(err)
	}
	if err := LdltSolve([]float32{-1}, []float32{1}); !errors.As(err, &s) || s.Junction != 0 {
		t.Fatal(err)
	}
	if err := LdltSolve([]float64{math.NaN()}, []float64{1}); !errors.As(err, &s) || s.Junction != 0 {
		t.Fatal(err)
	}
	if err := LdltSolve([]float64{}, []float64{}); err != nil {
		t.Fatal(err)
	}
	if err := LdltSolve([]float64{1, 1, 1}, []float64{1, 1}); invalidName(err) != "a" {
		t.Fatal(err)
	}
}
