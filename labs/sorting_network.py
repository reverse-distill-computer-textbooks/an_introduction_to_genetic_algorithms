"""Audit a tiny sorting-network search space without a random seed."""
from itertools import permutations, product

PAIRS = tuple((i, j) for i in range(4) for j in range(i + 1, 4))
BINARY = tuple(product(range(2), repeat=4))
PERMUTATIONS = tuple(permutations(range(4)))


def apply(network, values):
    wires = list(values)
    for i, j in network:
        if wires[i] > wires[j]:
            wires[i], wires[j] = wires[j], wires[i]
    return tuple(wires)


def failures(network, inputs):
    return sum(apply(network, v) != tuple(sorted(v)) for v in inputs)


def main():
    for length in range(6):
        count = 0
        for network in product(PAIRS, repeat=length):
            good = failures(network, BINARY) == 0
            assert good == (failures(network, PERMUTATIONS) == 0)
            count += good
        print(f"length {length}: {count} of {6 ** length} sort")
    demo = ((0, 1), (2, 3), (0, 2), (1, 3), (1, 2))
    assert failures(demo, BINARY) == 0 and failures(demo[:-1], BINARY) > 0
    print(f"Removing last comparator: {failures(demo[:-1], BINARY)} binary failures")


if __name__ == "__main__":
    main()
