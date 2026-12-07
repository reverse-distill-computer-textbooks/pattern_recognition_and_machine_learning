# Pattern Recognition and Machine Learning

Original study notes for Christopher M. Bishop’s *Pattern Recognition and Machine Learning* (Springer, 2006; ISBN 978-0-387-31073-2). The [author-hosted edition](https://www.microsoft.com/en-us/research/publication/pattern-recognition-machine-learning/) and its [numbered contents](https://www.microsoft.com/en-us/research/wp-content/uploads/2006/01/Bishop-Pattern-Recognition-and-Machine-Learning-2006.pdf#page=13) establish the reading sequence. The notes, exercises, code and drawing here are independent.

## Read

From the repository root, start `python3 -m http.server 8000`, then open [the local reader](http://localhost:8000). Use the sidebar to browse or search the chapter text. Chapter pages link to runnable source, with syntax-highlighted previews. The reader uses pinned CDN assets; all chapters can also be read directly as Markdown.

## Run the labs

- [Ridge regression](chapters/03.md) compares two solvers over 2,187 small fits and checks that increasing the penalty shrinks the slope.
- [Gaussian mixture fitting](chapters/09.md) tests 243 cases including reversed labels, monotone likelihood and a symmetric initialization that does not separate the modes.

```sh
python3 examples/ridge.py
rustc --edition=2021 -D warnings examples/ridge.rs -o /tmp/prml-ridge
/tmp/prml-ridge
python3 examples/mixture.py
rustc --edition=2021 -D warnings examples/mixture.rs -o /tmp/prml-mixture
/tmp/prml-mixture
```

## Chapter index

### Chapters

- [01 · Introduction](chapters/01.md)
- [02 · Probability Distributions](chapters/02.md)
- [03 · Linear Models for Regression](chapters/03.md)
- [04 · Linear Models for Classification](chapters/04.md)
- [05 · Neural Networks](chapters/05.md)
- [06 · Kernel Methods](chapters/06.md)
- [07 · Sparse Kernel Machines](chapters/07.md)
- [08 · Graphical Models](chapters/08.md)
- [09 · Mixture Models and EM](chapters/09.md)
- [10 · Approximate Inference](chapters/10.md)
- [11 · Sampling Methods](chapters/11.md)
- [12 · Continuous Latent Variables](chapters/12.md)
- [13 · Sequential Data](chapters/13.md)
- [14 · Combining Models](chapters/14.md)

### Appendices

- [A · Data Sets](chapters/a.md)
- [B · Probability Distributions](chapters/b.md)
- [C · Properties of Matrices](chapters/c.md)
- [D · Calculus of Variations](chapters/d.md)
- [E · Lagrange Multipliers](chapters/e.md)

The [MIT license](LICENSE) applies to this project’s original content only, not to the book or its illustrations, data, or exercises. This companion is not affiliated with the author or publisher.
