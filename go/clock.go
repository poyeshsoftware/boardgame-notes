// Package chessclock parses club shorthand such as 5+3 into durations.
package chessclock

import (
	"fmt"
	"strconv"
	"strings"
	"time"
)

// Parse interprets whole minutes plus increment seconds. Values must be
// unsigned decimal integers, each at most 65535. Both cannot be zero.
func Parse(s string) (base, increment time.Duration, err error) {
	a, b, ok := strings.Cut(s, "+")
	m, e1 := strconv.ParseUint(a, 10, 16)
	sec, e2 := strconv.ParseUint(b, 10, 16)
	if !ok || e1 != nil || e2 != nil || (m == 0 && sec == 0) {
		return 0, 0, fmt.Errorf("invalid minutes+seconds clock %q", s)
	}
	return time.Duration(m) * time.Minute, time.Duration(sec) * time.Second, nil
}
