export module aoc.day02.part2;
import std;

export constexpr std::string_view sample_answer = "25";

export std::uint64_t solve(std::istream& input) {
    // Greedy moves exhaust each color before visiting the next available one
    // in backward order around the cycle, starting at red.
    constexpr std::string_view backward_from_red = "rvbgyo";
    std::uint64_t instructions = 0;
    std::size_t last_offset = 0;
    for (char color; input >> color;) {
        const auto offset = backward_from_red.find(color);
        if (offset == backward_from_red.npos) {
            throw std::invalid_argument("Unknown waypoint color");
        }
        ++instructions;
        last_offset = std::max(last_offset, offset);
    }

    // Each move covers a full lap minus the backward gap to its color.
    // Those gaps add up to the offset of the last color visited.
    return instructions * backward_from_red.size() - last_offset;
}
