---
name: aoc-solve
description: Solve a pasted Advent of Code puzzle in the aoc-2026-cpp project using the day's local inputs. Use for a new day's part 1, an unlocked part 2, or a retry after the user reports a rejected answer.
---

# Solve an Advent of Code part

Identify the day and part from the request and conversation. Start a new day with part 1. When the user supplies the unlocked part 2, continue in the same day. A rejection keeps the current part active.

1. Read the pasted rules, `dayNN/test.txt`, `dayNN/input.txt`, and the current part module. The user supplies both input files. Preserve their contents and formatting. If part 2 builds on part 1, read the accepted solution as well.
2. Implement the general solution in `dayNN/partP.cppm`. Keep its named module, `import std;`, and exported `solve(std::istream&)` entry point. Set `sample_answer` to the expected result for the supplied test input, as text. Use the puzzle's stated answer or derive it independently from the example. If there are multiple examples, match the answer to the fixture actually on disk.
3. From the C++ project root, run `just test D P` with the numeric day and part (for example, `just test 2 1`). Inspect the result. An empty `sample_answer` makes CTest skip the test even when the command succeeds. Resolve sample mismatches before running `just run D P` on the actual input.
4. Report the exact answer for submission and the sample result. The user submits the answer and reports acceptance or rejection. After part 1, wait for the user to paste part 2.

## Retry a rejected answer

Recheck the selected day, part, and input. Compare the implementation with the wording and use any feedback such as “too high” or “too low”. Reproduce a discrepancy with a small counterexample or an independent calculation. Keep extra fixtures temporary so the user's inputs remain intact. Fix the cause, rerun the sample and actual input, and report the corrected answer. Repeat on further rejection. If the evidence still yields the rejected value, investigate the discrepancy and ask for the specific missing detail needed to resolve it before proposing another value.
