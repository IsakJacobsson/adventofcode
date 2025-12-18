from mip import *

with open("input.txt", "r") as f:
    s = f.read().strip()


res = 0
for row in s.split("\n"):
    _, *switches, goal = row.split()
    goal = [int(i) for i in goal[1:-1].split(",")]
    switches = [[int(s) for s in switch[1:-1].split(",")] for switch in switches]
    print(goal)
    print(switches)

    w = [[0 for _ in range(len(switches))] for _ in range(len(goal))]

    for i, s in enumerate(switches):
        for b in s:
            w[b][i] = 1

    print(w)

    m = Model()

    x = [m.add_var(var_type=INTEGER, lb=0) for _ in range(len(switches))]

    m.objective = minimize(xsum(x[i] for i in range(len(switches))))

    for j in range(len(w)):
        m += xsum(w[j][i] * x[i] for i in range(len(switches))) == goal[j]

    m.optimize()

    for v in m.vars:
        res += v.x

print("------")
print(res)
