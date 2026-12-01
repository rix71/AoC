export module aoc.day01.part2;
import std;

export constexpr std::string_view sample_answer = "193050";

export std::int64_t solve(std::istream &input) {
  std::unordered_map<std::int64_t, std::size_t> counts;
  for (std::int64_t id; input >> id;) {
    ++counts[id];
  }

  std::array<std::pair<std::int64_t, std::size_t>, 3> rarest;
  if (counts.size() < rarest.size()) {
    throw std::invalid_argument("Expected at least three distinct container IDs");
  }
  std::ranges::partial_sort_copy(counts, rarest, [](const auto &lhs, const auto &rhs) {
    return lhs.second < rhs.second;
  });
  return rarest[0].first * rarest[1].first * rarest[2].first;
}
