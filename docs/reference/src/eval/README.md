# Evaluation

<!-- TODO -->

Evaluation means a list of statements in µcad source file is processed.
The result of this process is a `ModelTree`.

Evaluation can happen in two ways:

* When executing the *start code* inside a µcad source file
* When calling a `Symbol` like a `Circle(r = 4.0mm)`.

Evaluation runs the start code and returns a `ModelTree`, which can be rendered and exported.
