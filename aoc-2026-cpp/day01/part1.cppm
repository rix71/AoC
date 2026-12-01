export module aoc.day01.part1;
import std;

export constexpr std::string_view sample_answer = "186276";

export std::int64_t solve(std::istream &input) {
  std::unordered_map<std::int64_t, std::size_t> counts;
  for (std::int64_t id; input >> id;) {
    ++counts[id];
  }

  std::array<std::pair<std::int64_t, std::size_t>, 3> top;
  if (counts.size() < top.size()) {
    throw std::invalid_argument(
        "Expected at least three distinct container IDs");
  }
  std::ranges::partial_sort_copy(
      counts, top,
      [](const auto &lhs, const auto &rhs) { return lhs.second > rhs.second; });
  return top[0].first * top[1].first * top[2].first;
}
