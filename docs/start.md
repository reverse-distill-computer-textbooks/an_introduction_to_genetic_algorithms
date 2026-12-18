# Start here

An independent companion to Melanie Mitchell’s 1996 *An Introduction to Genetic Algorithms*. The reusable idea is a budgeted search loop: choose a representation, measure candidates, and compare selection and variation against a baseline at equal evaluation cost.

![Population search cycle](../diagrams/search-loop.svg)

## Reading path

Start with [the basics](01.md), then ask what a candidate means in [applications](02.md), how landscape assumptions affect [theory](04.md), and how to choose [operators and encodings](05.md).

## Sorting network lab

A fixed comparator sequence usually looks good on some inputs; the interesting question is whether it sorts on all of them. The four-wire lab uses binary counterexamples as fitness cases and independently checks decisions against distinct-rank permutations. The exhaustive sweep is an oracle for this small search space, not a scalable GA or a benchmark for one.

- [Python implementation](../labs/sorting_network.py)
- [Rust implementation](../labs/sorting_network.rs)
- [Run instructions and limits](../labs/README.md)
