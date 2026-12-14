package main

import (
	"fmt"

	activity "ricemath.com/activity"
)

func main() {
	{
		lambda, err := activity.NewInteraction(2, []float64{0, 0.4, -0.2, 0}, nil, nil, nil)
		if err != nil {
			panic(err)
		}
		x := []float64{0.3, 0.7}
		out := make([]float64, 2)
		err = activity.WilsonLnGamma(&lambda, 330, x, make([]float64, 2), out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		lambda, err := activity.NewInteraction(2, []float64{0, 0.4, -0.2, 0}, nil, nil, nil)
		if err != nil {
			panic(err)
		}
		x := []float64{0.3, 0.7}
		gx, err := activity.WilsonGibbsExcess(&lambda, 330, x, make([]float64, 2))
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", gx)
	}
	fmt.Println("--")
	{
		tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
		if err != nil {
			panic(err)
		}
		alpha := []float64{0, 0.3, 0.3, 0}
		x := []float64{0.3, 0.7}
		out := make([]float64, 2)
		err = activity.NrtlLnGamma(&tau, alpha, 330, x, make([]float64, 4), out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
		if err != nil {
			panic(err)
		}
		alpha := []float64{0, 0.3, 0.3, 0}
		x := []float64{0.3, 0.7}
		out := make([]float64, 4)
		err = activity.NrtlLnGammaDn(&tau, alpha, 330, x, make([]float64, 4), out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
		if err != nil {
			panic(err)
		}
		alpha := []float64{0, 0.3, 0.3, 0}
		x := []float64{0.3, 0.7}
		gx, err := activity.NrtlGibbsExcess(&tau, alpha, 330, x, make([]float64, 4))
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", gx)
	}
	fmt.Println("--")
	{
		tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
		if err != nil {
			panic(err)
		}
		r := []float64{1.2, 0.9}
		q := []float64{1.1, 0.8}
		x := []float64{0.3, 0.7}
		out := make([]float64, 2)
		err = activity.UniquacLnGamma(r, q, &tau, 330, x, make([]float64, 2), out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
		if err != nil {
			panic(err)
		}
		r := []float64{1.2, 0.9}
		q := []float64{1.1, 0.8}
		x := []float64{0.3, 0.7}
		out := make([]float64, 4)
		err = activity.UniquacLnGammaDn(r, q, &tau, 330, x, make([]float64, 2), out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		tau, err := activity.NewInteraction(2, []float64{0, -0.3, 0.2, 0}, []float64{0, -150, -420, 0}, nil, nil)
		if err != nil {
			panic(err)
		}
		r := []float64{1.2, 0.9}
		q := []float64{1.1, 0.8}
		x := []float64{0.3, 0.7}
		gx, err := activity.UniquacGibbsExcess(r, q, &tau, 330, x, make([]float64, 2))
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", gx)
	}
	fmt.Println("--")
	{
		fmt.Println(activity.UnifacWorkLen(2, 3))
	}
	fmt.Println("--")
	{
		groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
		if err != nil {
			panic(err)
		}
		psi, err := activity.NewInteraction(2, []float64{0, -0.2, 0.3, 0}, nil, nil, nil)
		if err != nil {
			panic(err)
		}
		x := []float64{0.3, 0.7}
		work := make([]float64, activity.UnifacWorkLen(2, 3))
		out := make([]float64, 2)
		err = activity.UnifacLnGamma(&groups, &psi, 330, x, work, out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
		if err != nil {
			panic(err)
		}
		psi, err := activity.NewInteraction(2, []float64{0, -0.2, 0.3, 0}, nil, nil, nil)
		if err != nil {
			panic(err)
		}
		x := []float64{0.3, 0.7}
		work := make([]float64, activity.UnifacWorkLen(2, 3))
		gx, err := activity.UnifacGibbsExcess(&groups, &psi, 330, x, work)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", gx)
	}
	fmt.Println("--")
	{
		groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
		if err != nil {
			panic(err)
		}
		psi, err := activity.NewInteraction(2, []float64{0, -0.2, 0.3, 0}, nil, nil, nil)
		if err != nil {
			panic(err)
		}
		x := []float64{0.3, 0.7}
		work := make([]float64, activity.UnifacWorkLen(2, 3))
		out := make([]float64, 2)
		err = activity.UnifacDortmundLnGamma(&groups, &psi, 330, x, work, out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		groups, err := activity.NewGroups(2, 2, []float64{1.0, 0.8, 0.6}, []float64{1.1, 0.9, 0.7}, []int{0, 0, 1}, []float64{1, 1, 0, 0, 1, 2})
		if err != nil {
			panic(err)
		}
		psi, err := activity.NewInteraction(2, []float64{0, -0.2, 0.3, 0}, nil, nil, nil)
		if err != nil {
			panic(err)
		}
		x := []float64{0.3, 0.7}
		work := make([]float64, activity.UnifacWorkLen(2, 3))
		gx, err := activity.UnifacDortmundGibbsExcess(&groups, &psi, 330, x, work)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", gx)
	}
	fmt.Println("--")
	{
		v := []float64{5.8e-5, 1.8e-5}
		delta := []float64{1.5e4, 2.3e4}
		x := []float64{0.3, 0.7}
		out := make([]float64, 2)
		err := activity.RegularLnGamma(v, delta, 300, x, out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		v := []float64{5.8e-5, 1.8e-5}
		delta := []float64{1.5e4, 2.3e4}
		x := []float64{0.3, 0.7}
		out := make([]float64, 4)
		err := activity.RegularLnGammaDn(v, delta, 300, x, out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		v := []float64{5.8e-5, 1.8e-5}
		delta := []float64{1.5e4, 2.3e4}
		x := []float64{0.3, 0.7}
		gx, err := activity.RegularGibbsExcess(v, delta, 300, x)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", gx)
	}
	fmt.Println("--")
	{
		v := []float64{5.8e-5, 1.8e-5}
		delta := []float64{1.5e4, 2.3e4}
		x := []float64{0.3, 0.7}
		out := make([]float64, 2)
		err := activity.RegularFloryHugginsLnGamma(v, delta, 300, x, out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		v := []float64{5.8e-5, 1.8e-5}
		delta := []float64{1.5e4, 2.3e4}
		x := []float64{0.3, 0.7}
		out := make([]float64, 4)
		err := activity.RegularFloryHugginsLnGammaDn(v, delta, 300, x, out)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", out)
	}
	fmt.Println("--")
	{
		v := []float64{5.8e-5, 1.8e-5}
		delta := []float64{1.5e4, 2.3e4}
		x := []float64{0.3, 0.7}
		gx, err := activity.RegularFloryHugginsGibbsExcess(v, delta, 300, x)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", gx)
	}
	fmt.Println("--")
	{
		v, err := activity.MargulesLnGamma(1.0, 1.5, 0.4)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", v)
	}
	fmt.Println("--")
	{
		v, err := activity.MargulesLnGammaDx(1.0, 1.5, 0.4)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", v)
	}
	fmt.Println("--")
	{
		v, err := activity.MargulesGibbsExcess(1.0, 1.5, 0.4)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", v)
	}
	fmt.Println("--")
	{
		v, err := activity.MargulesStability(1.0, 1.5, 0.4)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", v)
	}
	fmt.Println("--")
	{
		v, err := activity.VanLaarLnGamma(1.0, 1.5, 0.4)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", v)
	}
	fmt.Println("--")
	{
		v, err := activity.VanLaarLnGammaDx(1.0, 1.5, 0.4)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", v)
	}
	fmt.Println("--")
	{
		v, err := activity.VanLaarGibbsExcess(1.0, 1.5, 0.4)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", v)
	}
	fmt.Println("--")
	{
		v, err := activity.VanLaarStability(1.0, 1.5, 0.4)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.6f\n", v)
	}
	fmt.Println("--")
	{
		psat := []float64{8.0e4, 3.0e4}
		x := []float64{0.3, 0.7}
		y := make([]float64, 2)
		lnGamma := func(x, out []float64) error {
			g, err := activity.MargulesLnGamma(1.0, 1.5, x[0])
			if err != nil {
				return err
			}
			out[0], out[1] = g[0], g[1]
			return nil
		}
		p, err := activity.BubblePressure(psat, x, lnGamma, y)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.2f %.6f\n", p, y)
	}
	fmt.Println("--")
	{
		psat := []float64{8.0e4, 3.0e4}
		y := []float64{0.3, 0.7}
		x := make([]float64, 2)
		lnGamma := func(x, out []float64) error {
			g, err := activity.MargulesLnGamma(1.0, 1.5, x[0])
			if err != nil {
				return err
			}
			out[0], out[1] = g[0], g[1]
			return nil
		}
		p, err := activity.DewPressure(psat, y, lnGamma, make([]float64, 2), x)
		if err != nil {
			panic(err)
		}
		fmt.Printf("%.2f %.6f\n", p, x)
	}
	fmt.Println("--")
}
