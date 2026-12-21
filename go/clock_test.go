package chessclock

import (
	"testing"
	"time"
)

func TestControls(t *testing.T) {
	m, s, err := Parse("5+3")
	if err != nil || m != 5*time.Minute || s != 3*time.Second {
		t.Fatal(m, s, err)
	}
	for _, x := range []string{"0+1", "3+0"} {
		if _, _, err := Parse(x); err != nil {
			t.Fatal(x)
		}
	}
	for _, x := range []string{"0+0", "3.5+0", "-1+0", "5+", "5+1+2", "65536+1"} {
		if _, _, err := Parse(x); err == nil {
			t.Fatal(x)
		}
	}
}
