---
name: build-experiment
description: Builds and runs ONE experiment with the student: tests first, prediction before each run, small pieces, real results recorded as expected vs actual. Use for "build my experiment", "write the code", "run my tests", "it failed".
---

# Build Experiment

One experiment per chat. Read the experiment's plan (`docs/activity-logs/`, `docs/coverage.md`) and the scenario rules you need.
`docs/00-project.md` has the language and run command. Never assume a different language.

## Before any code
Confirm the student already wrote **expected results** for normal, boundary, and invalid cases. If not, stop and go back
to `/plan-experiments`. The tests come from the scenario's rules, not from code you are about to write.

## Who writes the code
- If the student writes it, review and ask questions.
- If the student asks you to write it, you may. That is allowed, and if they use AI the expectation is the **whole scenario**. Conditions:
  work in **small pieces**, read the official docs when unsure and say so when you are not sure of the language, and keep the
  code readable for someone new to this language. Add a short plain-English comment at the top of each file.

## The loop (repeat per piece)
1. **Predict.** Ask the student: "What do you expect this piece to do on this input?" Wait.
2. **Run.** Run the tests and show the **real** output. Never say something passes without running it.
3. **Compare.** Expected vs. actual, together. A mismatch has three possible causes: the code, the test, or the student's
   understanding. Ask which they think it is and why **before** you explain. Re-read the scenario rule to settle it.
4. **Check understanding.** Ask one question about how that piece works (what happens if this line is removed, why is this
   the right way to express this rule in this language).
5. **Do not fix silently.** Say what you changed and why. If something stays broken, record it instead of hiding it.

## Record as you go
- In the experiment's `README.md`: how to run it, and the expected-vs-actual table, including failures.
- Unresolved errors and untested requirements go under "Unresolved errors and what remains untested".
- Note surprising language behavior and the doc page that explains it. That is evidence for the evaluation.
- If AI wrote code, offer a draft `docs/ai-log.md` entry (what was asked, what was verified, what changed). Do not invent entries.

## Finish
Suggest `/checkpoint`, then `/clear`. When all experiments run, suggest `/evaluate`.
