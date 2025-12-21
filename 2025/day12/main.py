with open("input.txt", "r") as f:
    s = f.read().strip()

piece_sizes = [7, 5, 7, 6, 7, 7]

rows = s.split("\n")

res = 0
for row in rows:
    f, p = row.split(": ")
    x1, x2 = map(int, f.split("x"))
    area = x1 * x2

    num_pieces = [int(i) for i in p.split()]
    used_area = 0
    for pidx in range(len(num_pieces)):
        used_area += piece_sizes[pidx] * num_pieces[pidx]

    if used_area < area:
        res += 1

print(res)
