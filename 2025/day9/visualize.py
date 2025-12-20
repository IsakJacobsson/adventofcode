import numpy as np
from PIL import Image

with open("input.txt", "r") as f:
    s = f.read().strip()

rows = s.split("\n")
nbr_rows = len(rows)

# These depend on the input
grid_size = 1000
div = 100

# Start with a empty grid
grid = np.full((grid_size, grid_size), 0, dtype=np.uint8)

# Keep track of previous point to be able to draw lines between them
prevx = 0
prevy = 0

for row in rows:
    x, y = map(int, row.split(","))

    # The actual diff between the biggest and smallest points are ca 100000 units
    # Divide by div to get a more reasonable image size
    x = x // div
    y = y // div

    # Draw lines between the previous and current point
    if x == prevx:
        miny = min(prevy, y)
        maxy = max(prevy, y)
        for line_y in range(miny, maxy):
            grid[line_y][x] = 255
    if y == prevy:
        minx = min(prevx, x)
        maxx = max(prevx, x)
        for line_x in range(minx, maxx):
            grid[y][line_x] = 255
        # Check which points are the long horizontal line in the middle of the resulting image
        if maxx - minx > 200:
            print(row.split(","))
    prevx = x
    prevy = y

    # Draw current point
    grid[y][x] = 255

# Use library to show the grid as an image
img = Image.fromarray(grid)
img.show()
