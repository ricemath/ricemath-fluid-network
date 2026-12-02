package fluidnetwork

import "testing"

func headlossReplays[T Float](t *testing.T) {
	t.Helper()
	c := counts(replayEntry(t, "hazen_williams_loss", func(a []T) ([2]T, error) { return HazenWilliamsLoss(a[1], a[2], a[3], a[4]) }))
	if c != [3]int{130, 4, 60} {
		t.Fatal(c)
	}
	want := [3]int{9, 1, 0}
	if is32[T]() {
		want[1] = 2
	}
	if c := counts(replay(t, "hazen_williams_resistance", func(a []T) (T, error) { return HazenWilliamsResistance(a[0], a[1], a[2]) })); c != want {
		t.Fatal(c)
	}
}

func TestHazenWilliamsLossHazenWilliamsResistanceReplays(t *testing.T) {
	headlossReplays[float64](t)
	headlossReplays[float32](t)
}
