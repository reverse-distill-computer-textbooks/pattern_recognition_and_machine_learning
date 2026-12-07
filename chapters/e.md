# E · Lagrange Multipliers

[Author-hosted 2006 contents and text](https://www.microsoft.com/en-us/research/wp-content/uploads/2006/01/Bishop-Pattern-Recognition-and-Machine-Learning-2006.pdf#page=20)

## Handle constraints explicitly

For differentiable minimization of f(x) with equality g(x)=0, define L=f+λg. At a regular constrained interior optimum, ∇_x L=0 together with g=0. Geometrically the gradient of the objective has no component along a feasible tangent. This is generally a stationarity condition, not a guarantee that the candidate is feasible, unique, or even a minimum. A constraint whose gradient vanishes can violate regularity and need separate analysis.

For inequalities hᵢ(x)≤0 in a minimization, use L=f+Σλᵢhᵢ with λᵢ≥0. Under appropriate constraint qualifications, the Karush–Kuhn–Tucker conditions include feasibility, stationarity, dual feasibility and complementary slackness λᵢ hᵢ(x)=0. Inactive inequalities have zero multiplier, but an active constraint can also have zero multiplier. State sign conventions before checking conditions. In a convex problem with differentiable convex objective and convex feasible constraints, a feasible KKT point is sufficient for optimality.

## Worked example: an active resource limit

Minimize f(a,b)=(a−3)²+(b−1)² subject to a+b≤2. The unconstrained (3,1) violates the bound, so inspect the boundary. With h=a+b−2, stationarity gives a=3−λ/2 and b=1−λ/2. On the boundary, a+b=4−λ=2, giving λ=2 and (a,b)=(2,0). The sign λ≥0, equality in the bound, and stationarity all hold. Since the feasible set is a half-plane and the objective is strictly convex, this is the unique global minimizer.

## Original practice check

**Question:** If the bound is relaxed to a+b≤5, what is the multiplier at the optimum? **Answer:** Zero. The unconstrained optimum (3,1) is feasible with strict slack, so complementary slackness forces λ=0.
