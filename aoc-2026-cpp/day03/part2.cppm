export module aoc.day03.part2;
import std;

export constexpr std::string_view sample_answer = "50";

export auto solve(std::istream& input) {
    std::vector<std::string> grid;
    std::vector<std::pair<std::size_t, std::size_t>> trees;
    for (std::string row; input >> row;) {
        for (std::size_t x = 0; x < row.size(); ++x) {
            if (row[x] == '#') {
                trees.emplace_back(x, grid.size());
            }
        }
        grid.push_back(std::move(row));
    }

    std::uint64_t squares = 0;
    for (std::size_t i = 0; i < trees.size(); ++i) {
        const auto [x, y] = trees[i];
        // Start at the topmost tree (leftmost on a tie) and follow its rightward edge.
        for (std::size_t j = i + 1; j < trees.size(); ++j) {
            const auto [right_x, right_y] = trees[j];
            if (right_x <= x) {
                continue;
            }
            const auto dx = right_x - x;
            const auto dy = right_y - y;
            // Rotating the edge (dx, dy) by 90 degrees gives the offset (-dy, dx).
            if (dy <= x && dx < grid.size() - right_y &&
                grid[y + dx][x - dy] == '#' && grid[right_y + dx][right_x - dy] == '#') {
                ++squares;
            }
        }
    }
    return squares;
}
