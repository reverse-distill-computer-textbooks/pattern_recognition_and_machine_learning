# C · Properties of Matrices

[Author-hosted 2006 contents and text](https://www.microsoft.com/en-us/research/wp-content/uploads/2006/01/Bishop-Pattern-Recognition-and-Machine-Learning-2006.pdf#page=20)

## Check shapes and the kind of matrix

If X has n observations and d features, XᵀX is d×d and XXᵀ is n×n. The identity vᵀXᵀXv=‖Xv‖² proves that XᵀX is positive semidefinite. It is strictly positive definite only when X has full column rank. Symmetry by itself is not enough for positive definiteness: diagonal entries 2 and −1 give a counterexample. For a symmetric positive-definite covariance, Cholesky factoring supports solves and log-determinants without explicitly computing an inverse.

Cyclic trace identities are useful for rewriting a scalar objective: tr(AB)=tr(BA) for compatible shapes, but tr(ABC) need not equal tr(ACB). In differentials, if A is nonsingular, d(A⁻¹)=−A⁻¹(dA)A⁻¹, and if det A>0 then d log det A=tr(A⁻¹dA). These follow by differentiating AA⁻¹=I and the determinant respectively. Keep the orientation convention stated: writing df=tr(GᵀdA) defines the matrix gradient G in the Frobenius inner product.

## Worked example: evaluate a quadratic without forming precision

Suppose the covariance is A=[[4,2],[2,2]] and the centered observation is r=(2,0). Solve A z=r: the second equation gives z₂=−z₁, and the first gives z₁=1, z₂=−1. Then rᵀA⁻¹r=rᵀz=2. The principal minors 4 and 4 are positive, so this is a valid positive-definite covariance. In a larger numeric problem, use a stable factorization and check the residual ‖Az−r‖. That is often simpler and more reliable than inverting and then multiplying.

## Original practice check

**Question:** If one feature column is exactly twice another, can XᵀX still be invertible merely because n>d? **Answer:** No. A nonzero coefficient vector combining those two columns cancels them, so Xv=0 and XᵀX has a null direction.
