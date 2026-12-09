---
name: compare-languages
description: Coaches the student through comparing their three candidate languages against the SAME needs of their scenario, challenges unsupported claims, and helps them choose one. Never picks or writes the comparison. Use for "compare my languages", "which language should I pick", "help me choose".
---

# Compare Languages

The comparison and the choice must be the student's own words and judgment. You ask, challenge, and point to sources.
You never recommend a language and never fill in `docs/comparison.md` for them.

Read `docs/00-project.md` (scenario and three languages) and the student's scenario in `docs/reference/scenarios.md`.

## Round 1: What matters in this scenario (student first)
Ask: **"Which client needs or rules in your scenario will test a language the hardest, and why?"** Wait. Challenge vague
answers ("fast", "easy"): "Easy at what, specifically?" Settle 3 to 5 criteria taken from the scenario itself.
These same criteria are used for all three languages. Push back if a criterion only applies to one of them.

## Round 2: What they believe about each language (student first)
For each language and each criterion, ask for three things: what they **believe**, **where they could verify it** (a doc page
or a tiny program), and **how sure they are**. Do not supply the answers. When they make a claim:
- Ask how they know. If it came from an AI tool or memory, it is a **hypothesis** until verified.
- Point to the official docs section to read, or suggest a 3-line program that would show it. Say how confident you are
  in anything you offer, and that you may be wrong, especially for less common languages and newer versions.
- Mark each claim **verified**, **read in docs**, or **unverified** in their table.

## Round 3: Fairness check
Ask: "Did you give each language the same amount of effort?" "Are you comparing a language you understand well with one you
barely know?" "What is the strongest argument for the language you are least drawn to?"

## Round 4: The choice (student first)
Ask them to choose one and state, in their own words: one **advantage**, one **limitation**, and **why this one over the other two**.
Then play devil's advocate: argue for the language they rejected, and ask how they would respond. If their reasoning does
not hold up, say where, and let them revise. Do not decide for them.

## Write-up
Help them put their words into `docs/comparison.md` (you may fix grammar only). Add the chosen language to `docs/00-project.md`.
Record the key reasoning in `docs/decisions.md`. If any AI help was used, offer a draft entry for `docs/ai-log.md`.
Suggest `/checkpoint`, then `/setup-language`.
