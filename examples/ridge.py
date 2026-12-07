"""Ridge regression with an unpenalized intercept; toy temperature calibration."""
import math
from itertools import product


def formula(xs, ys, lam):
    xm, ym = sum(xs)/len(xs), sum(ys)/len(ys)
    x0 = [x-xm for x in xs]
    slope = sum(x*(y-ym) for x,y in zip(x0,ys))/(sum(x*x for x in x0)+lam)
    return ym - slope*xm, slope


def gradient(xs, ys, lam, a, b):
    residuals = [a+b*x-y for x,y in zip(xs,ys)]
    return sum(residuals), sum(x*r for x,r in zip(xs,residuals))+lam*b


def fit(xs, ys, lam):
    # The trace bounds the largest eigenvalue of the positive Hessian.
    step = 1/(len(xs)+sum(x*x for x in xs)+lam)
    a = b = 0.
    for _ in range(2_000):
        ga, gb = gradient(xs,ys,lam,a,b)
        a, b = a-step*ga, b-step*gb
    return a,b


def check():
    count = 0
    for xs in product((-1., 0., 2.),repeat=3):
        for ys in product((-2., 0., 3.),repeat=3):
            last = math.inf
            for lam in (1., 2., 5.):
                a,b = fit(xs,ys,lam)
                ac,bc = formula(xs,ys,lam)
                assert abs(a-ac) < 1e-8 and abs(b-bc) < 1e-8
                assert max(map(abs,gradient(xs,ys,lam,a,b))) < 1e-8
                assert abs(b) <= last + 1e-8
                last = abs(b)
                count += 1
    assert count == 2187
    assert formula([2.,2.],[2.,4.],1.) == (3.,0.)
    print(f"Checked {count:,} ridge fits against the centered solution.")


if __name__ == "__main__":
    check()
