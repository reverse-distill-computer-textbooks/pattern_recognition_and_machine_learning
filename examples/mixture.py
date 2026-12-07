"""EM for the two means of a unit-variance, equal-weight Gaussian mixture."""
from itertools import product
from math import exp, log1p


def estep(x, a, b):
    la, lb = -.5*(x-a)**2, -.5*(x-b)**2
    if la >= lb:
        w = exp(lb-la)
        return 1/(1+w), la + log1p(w)
    w = exp(la-lb)
    return w/(1+w), lb + log1p(w)


def likelihood(xs, a, b):
    # Additive normalization constants do not affect comparison across means.
    return sum(estep(x,a,b)[1] for x in xs)


def fit(xs, a, b):
    for _ in range(60):
        pairs = [(x,estep(x,a,b)[0]) for x in xs]
        wa = sum(w for _,w in pairs)
        wb = sum(1-w for _,w in pairs)
        na = sum(x*w for x,w in pairs)/wa
        nb = sum(x*(1-w) for x,w in pairs)/wb
        assert likelihood(xs,na,nb) >= likelihood(xs,a,b)-1e-10
        a,b = na,nb
    return a,b


def check():
    count = 0
    for jitter in product((-.5, 0., .5), repeat=4):
        xs = [base+dx for base,dx in zip((-4.,-3.,3.,4.),jitter)]
        for starts in ((-2.,2.),(-3.,1.),(-1.,3.)):
            a,b = fit(xs,*starts)
            c,d = fit(xs,*reversed(starts))
            assert a < -2.5 and b > 2.5
            assert abs(a-d)+abs(b-c) < 1e-9
            count += 1
    # Both means initialized at the sample mean are a fixed point, not a good solution.
    xs = [-4.,-3.,3.,4.]
    assert fit(xs,0.,0.) == (0.,0.)
    assert likelihood(xs,*fit(xs,-1.,1.)) > likelihood(xs,0.,0.)
    assert estep(-1000.,-2.,2.)[0] == 1.
    assert count == 243
    print("Checked 243 mixtures, monotone likelihood and label symmetry.")


if __name__ == "__main__":
    check()
