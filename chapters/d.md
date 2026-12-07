# D · Calculus of Variations

[Author-hosted 2006 contents and text](https://www.microsoft.com/en-us/research/wp-content/uploads/2006/01/Bishop-Pattern-Recognition-and-Machine-Learning-2006.pdf#page=20)

## Perturb a function, not just a vector

A functional assigns a scalar to a whole function. Specify the admissible functions and their boundary conditions before optimizing. For J[y]=∫F(x,y,y′)dx, consider admissible perturbations y+εη. The first variation is the coefficient of ε. If endpoints are fixed, then η vanishes there, allowing integration by parts to turn the η′ term into a coefficient of η. An interior stationary function then satisfies F_y−d(F_y′)/dx=0. If endpoints are free, the boundary term can instead impose natural boundary conditions and may not simply vanish.

## Worked example: a smooth reconstruction with a fixed average

Choose a continuously differentiable y on [0,1] with y(0)=y(1)=0 and average ∫y dx=m. Minimize J[y]=∫(y′)²dx. Write the constrained objective J[y]+λ(∫y dx−m). The stationarity equation is λ−2y″=0; hence y is a quadratic and the boundary values imply a form c x(1−x). Its average is c/6, so the candidate is y*=6m x(1−x).

Stationarity alone is not a minimum proof. For any admissible perturbation η with zero endpoints and zero integral, expand J[y*+η]=J[y*]+2∫y*′η′dx+∫(η′)²dx. Integration by parts gives ∫y*′η′dx=−∫y*″ηdx=0 since y*″ is constant and ∫η=0. The remaining term is nonnegative and is zero only for the zero admissible perturbation. Thus the solution really minimizes the functional in this class.

## Original practice check

**Question:** If the endpoint at x=1 is not fixed, can the previous proof simply discard the corresponding boundary term? **Answer:** No. The admissible η need not vanish there; stationarity must account for that boundary freedom, for example by requiring the appropriate endpoint coefficient to vanish.
