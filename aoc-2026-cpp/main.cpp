import std;
import AOC_SOLUTION_MODULE;

int main(int argc, char* argv[]) {
    const bool test = argc == 2 && std::string_view(argv[1]) == "--test";
    if (argc > 1 && !test) {
        std::print(std::cerr, "Usage: {} [--test]\n", argv[0]);
        return 1;
    }
    if (test && sample_answer.empty()) {
        std::print("Set sample_answer in the part module to enable this test.\n");
        return 77;
    }

    const auto path = std::string(AOC_DAY_DIR) + (test ? "/test.txt" : "/input.txt");
    std::ifstream input(path);
    if (!input) {
        std::print(std::cerr, "Could not open {}\n", path);
        return 1;
    }

    std::ostringstream answer;
    answer << solve(input);
    if (test && answer.view() != sample_answer) {
        std::print(std::cerr, "{}\nExpected: {}\nActual:   {}\n", path, sample_answer, answer.view());
        return 1;
    }
    std::print("{}\n", answer.view());
}
