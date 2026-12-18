# Sorting networks: when can the fitness test certify correctness?

An ordered list of compare-exchange operations is the genome. Use the count of unsorted binary inputs as a minimization objective. Testing only a sample can miss defects, so this lab checks all sixteen binary inputs. It enumerates every four-wire network with up to five comparators (9,331 networks) and cross-checks the zero-failure decision on all 24 permutations of distinct ranks. Counts of failures need not be the same across input sets. Network positions and repeated comparators are retained, so the totals count ordered lists, not equivalence classes.

Why does a binary witness suffice? Thresholding commutes with min and max. If a comparator network leaves an inversion on arbitrary ordered values, place a threshold between the two inverted values. The resulting binary output also contains an inversion. Permutations of distinct ranks provide a different finite oracle: a successful sort of any tie-broken refinement is still sorted when ties are restored.

The first successful length is minimal in this fixed search space, not a lower bound for arbitrary hardware architectures. This is an exhaustive fitness study, not an evolutionary run. For an extension, try evaluating candidates on only four binary tests and count the false passes before introducing mutation or selection.

Run from the repository root:

```sh
python3 labs/sorting_network.py
rustc --edition=2021 -D warnings labs/sorting_network.rs -o /tmp/sorting-network
/tmp/sorting-network
```
