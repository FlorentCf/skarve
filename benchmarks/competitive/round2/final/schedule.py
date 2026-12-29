"""One fixed series, with adjacent pairs and randomized balanced starting order."""
import random

from target import SHA, PREVIOUS

ROUNDS=61
SEED="pr20/8192801223/admin/one"
PATHS=("direct","auto","plan")
OBJECTS=(PREVIOUS,SHA)


def schedule():
    starts={}
    for i,method in enumerate(PATHS):
        order=[(k+i)%2 for k in range(ROUNDS)]
        random.Random(f"{SEED}/{method}").shuffle(order)
        starts[method]=[i%2]+order
    for rep in range(ROUNDS+1):
        block=list(PATHS)
        random.Random(f"{SEED}/{rep}").shuffle(block)
        for pos,method in enumerate(block):
            first=starts[method][rep]
            for j in (0,1):
                yield rep,2*pos+j,method,OBJECTS[first^j]
