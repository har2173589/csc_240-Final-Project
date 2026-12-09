---
name: plan-experiments
description: Coaches the student through splitting their scenario into two or more small experiments, writing a requirements coverage check, and writing test cases with expected results BEFORE any code. Use for "plan my experiments", "what should I test", "coverage check".
---

# Plan Experiments

The student designs the experiments. You question the design and spot gaps. Read `docs/00-project.md` and the student's
scenario in `docs/reference/scenarios.md` (client needs, rules, sample data), and `docs/reference/designing-experiments.md`.

## Step 1: List the requirements (you do the reading)
List every client need and rule of the student's scenario as a plain numbered list. Do not suggest experiments yet.

## Step 2: Split the scenario (student first)
Ask: **"How would you split this into small experiments? What question does each one answer?"** Wait.
- At least two experiments is the goal. One is fine only with a clear reason.
- Each should be small enough to run on its own. If the plan is too large to finish, say so and ask what they would cut.
- If the student plans to use AI, the plan should cover the **whole scenario**. If not, a smaller set that still covers the
  main requirements is fine, and they should say what they will not get to.

## Step 3: Coverage check
Build `docs/coverage.md` with them. For every requirement, ask which experiment tests it. Point out any requirement with no
experiment, and ask where it fits. Do not assign for them.

## Step 4: Tests first (student first)
For each experiment, ask the student to write test inputs **and the expected results** before any code: a normal case, a
boundary or near-miss case, and an invalid or conflicting case.
- Where the scenario gives sample data and expected results, use them as written.
- For gaps, **ask instead of telling**: "What should happen if two requests arrive at exactly the same time?" Make them decide
  the expected result from the rules, then check it against the scenario text. If a rule does not settle it, note it as a decision.
- Check expected results against the rules and sample data, and flag any that look wrong. Let the student correct them.

## Step 5: Record the plan
Put the plan in the student's words into `docs/coverage.md` and into an activity log per experiment in `docs/activity-logs/`
(copy `_template.md`, name it `exp1-<name>.md`, and fill the **Plan** section). Create `experiments/exp1-<name>/` from
`experiments/_experiment-template/`. Grammar fixes only.

Finish by suggesting `/checkpoint`. If it is by Dec 3, mention the `plan` tag. Then `/clear` and `/build-experiment`.
