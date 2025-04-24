with open("rack_leaves.txt", "r", encoding="utf-8") as file:
    rack_leaves = file.read().splitlines()

    num_rack_leaves = len(rack_leaves)
    index = 0
    total_avg_score = 0
    for line in rack_leaves:
        leave, times_seen, total_score = line.split(";")

        if index == num_rack_leaves / 2:
            print("median", leave, int(total_score) / int(times_seen))

        total_avg_score += int(total_score) / int(times_seen)

        index += 1

    print("average", total_avg_score / num_rack_leaves)
