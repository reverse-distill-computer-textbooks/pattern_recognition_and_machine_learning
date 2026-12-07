# B · Probability Distributions

[Author-hosted 2006 contents and text](https://www.microsoft.com/en-us/research/wp-content/uploads/2006/01/Bishop-Pattern-Recognition-and-Machine-Learning-2006.pdf#page=20)

## Start with support, then choose a family

Use Bernoulli for an individual binary outcome and binomial for the number of successes in a fixed number of independent common-probability trials. Use a categorical law for one of several labels, and a multinomial distribution for counts across labels. Counts are not generic real-valued variables: the multinomial counts sum to the number of trials, which couples their variation even when individual trials are independent.

A beta distribution is over an unknown probability in [0,1], not over the observed binary outcome. Dirichlet generalizes that probability-vector prior to a simplex; each coordinate is nonnegative and the values sum to one. A gamma distribution is supported on positive values and is often convenient for rates and precisions. Check whether parameters use scale or rate: if α is shape and β is rate, the mean is α/β, not αβ.

## Match joint structure and tail behavior

A multivariate Gaussian uses a mean vector and a covariance matrix; predictability across features is expressed by off-diagonal entries, while an independent univariate Gaussian has no such cross-feature dependence. The Wishart distribution is over positive-definite matrices under appropriate parameter conditions and can act as a prior for precision. A Gaussian–Wishart or Gaussian–gamma model keeps uncertain means and precisions in a joint law; it is not equivalent to treating their marginal estimates as fixed. Student’s t has heavier tails than a Gaussian with comparable central scale and is useful for robust modeling or as a predictive distribution after marginalizing uncertainty in the precision. The von Mises family represents circular data such as a direction, where 359° and 1° are neighbors rather than opposite examples.

## Worked example: distinguish observation and parameter estimates

Take an original calibration example with six successes and two failures from an unknown Bernoulli probability μ. A beta prior with shapes (2,3) has density proportional to μ¹(1−μ)². Multiplying by the likelihood μ⁶(1−μ)² produces a beta posterior with shapes (8,5). The posterior predictive probability of one success is 8/13≈0.615, not the sample fraction 6/8=0.75. Those quantities answer different questions under different assumptions.

## Original practice check

**Question:** Why is it wrong to replace a direction centered around north by an ordinary mean of raw readings 359° and 1°? **Answer:** The numerical mean 180° ignores circular equivalence. On a circle the two directions are close to 0°; use a circular representation or distribution.
