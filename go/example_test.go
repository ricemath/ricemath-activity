package activity_test

import (
	"errors"
	"fmt"

	activity "github.com/ricemath/ricemath-activity-rust/go"
)

func ExampleMargulesLnGamma() {
	// docs:start
	// First successful Margules row: case 501.
	gamma, err := activity.MargulesLnGamma(1.2000000476837158, 0.800000011920929, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("margules ln_gamma: %.10g %.10g\n", gamma[0], gamma[1])
	// docs:end

	// Output:
	// margules ln_gamma: 1.200000048 0
}

func ExampleNrtlLnGammaDn() {
	// Derivative at the first successful NRTL value row, case 101.
	tau, err := activity.NewInteraction(2, []float64{0.0, -0.30000001192092896, 0.20000000298023224, 0.0}, []float64{0.0, -150.0, -420.0, 0.0}, nil, nil)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	alpha := []float64{0.0, 0.30000001192092896, 0.30000001192092896, 0.0}
	x := []float64{0.0, 1.0}
	work := make([]float64, 2*len(x))
	out := make([]float64, len(x)*len(x))
	if err := activity.NrtlLnGammaDn(&tau, alpha, 250.0, x, work, out); err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("nrtl ln_gamma_dn: %.10g %.10g %.10g %.10g\n", out[0], out[1], out[2], out[3])
	// Output:
	// nrtl ln_gamma_dn: 4.987550091 0 -2.220446049e-16 0
}

func ExampleUnifacWorkLen() {
	// First successful UNIFAC value row: case 301, n = 2, g = 5.
	fmt.Printf("unifac work length: %d\n", activity.UnifacWorkLen(2, 5))
	// Output:
	// unifac work length: 17
}

func ExampleUniquacLnGamma() {
	// First successful UNIQUAC row: case 201.
	tau, err := activity.NewInteraction(2, []float64{0.0, -0.30000001192092896, 0.20000000298023224, 0.0}, []float64{0.0, -150.0, -420.0, 0.0}, nil, nil)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	r := []float64{2.1054999828338623, 0.9200000166893005}
	q := []float64{1.972000002861023, 1.399999976158142}
	x := []float64{0.0, 1.0}
	work := make([]float64, len(x))
	out := make([]float64, len(x))
	if err := activity.UniquacLnGamma(r, q, &tau, 250.0, x, work, out); err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("uniquac ln_gamma: %.10g %.10g\n", out[0], out[1])
	// Output:
	// uniquac ln_gamma: 5.002625335 0
}

func Example_errors() {
	// docs:start
	// First Wilson NoValue row: case 6.
	lambda, err := activity.NewInteraction(2, []float64{0.0, 800.0, 0.0, 0.0}, nil, nil, nil)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	x := []float64{0.5, 0.5}
	work := make([]float64, activity.WilsonWork*len(x))
	out := make([]float64, len(x))
	err = activity.WilsonLnGamma(&lambda, 300.0, x, work, out)
	fmt.Printf("no value: %t\n", errors.Is(err, activity.ErrNoValue))
	var detail *activity.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	// docs:end

	// Output:
	// no value: true
	// reason: result is not finite
}
