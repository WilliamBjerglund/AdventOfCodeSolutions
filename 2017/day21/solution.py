import numpy as np

PATTERN = ".#./..#/###"


def to_array(pattern): # make char array
    rows = pattern.split("/")
    return np.array([list(row) for row in rows])

def to_pattern(array): # make pattern string
    return "/".join("".join(row) for row in array)

def get_pattern_variants(pattern): # get all variants of a pattern (rotations and flips)
    arr = to_array(pattern)
    variants = set()

    for _ in range(4):
        variants.add(to_pattern(arr))
        variants.add(to_pattern(np.fliplr(arr)))
        arr = np.rot90(arr, -1)  # clockwise

    return variants