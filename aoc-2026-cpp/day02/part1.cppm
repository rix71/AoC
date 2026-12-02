export module aoc.day02.part1;
import std;

export constexpr std::string_view sample_answer = "16";

export std::uint64_t solve(std::istream& input) {
    constexpr std::string_view colors = "roygbv";
    std::uint64_t distance = 0;
    for (char instruction; input >> instruction;) {
        const auto next = colors.find(instruction);
        if (next == colors.npos) {
            throw std::invalid_argument("Unknown waypoint color");
        }

        const auto current = distance % colors.size();
        if (next > current) {
            distance += next - current;
        } else {
            distance += colors.size() - current + next;
        }
    }
    return distance;
}
