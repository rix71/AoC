export module aoc.day03.part1;
import std;

export constexpr std::string_view sample_answer = "30";

export auto solve(std::istream& input) {
    std::vector<std::string> grid;
    for (std::string row; input >> row;) {
        grid.push_back(std::move(row));
    }

    std::uint64_t squares = 0;
    for (std::size_t y = 0; y < grid.size(); ++y) {
        for (std::size_t x = 0; x < grid[y].size(); ++x) {
            if (grid[y][x] != '#') {
                continue;
            }
            const auto limit = std::min(grid.size() - y, grid[y].size() - x);
            for (std::size_t side = 1; side < limit; ++side) {
                if (grid[y][x + side] == '#' && grid[y + side][x] == '#' &&
                    grid[y + side][x + side] == '#') {
                    ++squares;
                }
            }
        }
    }
    return squares;
}
