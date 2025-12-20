with open("input.txt", "r") as f:
    s = f.read().strip()

rows = s.split("\n")
nbr_points = len(rows)

all_points = []

for row in rows:
    x, y = map(int, row.split(","))

    all_points.append((x, y))

largest_area = 0

for idx1 in range(nbr_points):
    x1, y1 = all_points[idx1]
    for idx2 in range(idx1 + 1, nbr_points):
        x2, y2 = all_points[idx2]

        xmin = min(x1, x2)
        xmax = max(x1, x2)
        ymin = min(y1, y2)
        ymax = max(y1, y2)

        # From visualization (visualization.py) its known that the resulting area cant cross these lines
        if ymin < 50089 < ymax or ymin < 48701 < ymax:
            continue

        invalid_pair = False
        for x_other, y_other in all_points:
            if xmin < x_other < xmax and ymin < y_other < ymax:
                invalid_pair = True
                break

        if invalid_pair:
            continue

        area = (abs(x1 - x2) + 1) * (abs(y1 - y2) + 1)
        largest_area = max(area, largest_area)

print(largest_area)
