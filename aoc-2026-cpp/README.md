# Advent of Code 2026

Each directory from `day01` through `day12` contains a `part1.cppm` and a
`part2.cppm`. Each part builds as a separate executable with its own module
(for example, `aoc.day01.part1`). Implement `solve(std::istream& input)` in the
corresponding file and return a printable answer, such as an integer or a
string.

## Build and run

Use CMake 3.28 or newer, Ninja 1.11 or newer, and Clang 23 with
`clang-scan-deps-23` and the libc++ and libc++abi development packages.
The preset selects `clang++-23` in C++23 mode. CMake builds the `std` module
from the installed libc++ module source and shares it across all parts.

Save the puzzle input in the day's `input.txt` and the example in its
`test.txt`. Both parts read these files at runtime, so you can edit the inputs
without rebuilding. CMake creates empty files for any missing inputs during
configuration. The input files are ignored by Git.

With `just` installed, build and run a part on its actual input from the
project directory:

```sh
just run 1 1
```

The first argument selects the day and the second selects the part. You can
also use CMake directly:

```sh
cmake --preset clang23
cmake --build build --target day01_part1
./build/day01_part1
```

## Editor setup

Run `cmake --preset clang23` to create the `compile_commands.json` symlink
in the project root. On a fresh checkout, run `cmake --build build` once
to generate the module maps clangd needs for imports. Open this directory in
VS Code with the clangd extension to use the workspace settings for
`clangd-23`. In other editors, launch the language server from the project
root with `clangd-23 --experimental-modules-support --compile-commands-dir=.`
so it can find the build command for libc++'s module source as well.

## Test against an example

Put the example input in the day's `test.txt`. In each part's module, set
`sample_answer` to the expected output as text, even for numeric answers.
For example, Day 1 part 1 uses:

```cpp
export constexpr std::string_view sample_answer = "186276";
```

Run `just test 1 1` to build and check Day 1 part 1. A mismatch shows the
expected and actual answers. An empty `sample_answer` marks the test as
skipped. Day 1 uses the sample answers from the Rust project.

To run all sample tests:

```sh
cmake --preset clang23
cmake --build build
ctest --test-dir build --output-on-failure
```
