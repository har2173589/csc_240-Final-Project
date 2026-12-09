---
name: grill-me
description: Interviews the student, in short rounds where THEY answer first, to stress-test a decision such as choosing a scenario or candidate languages, scoping an experiment, or interpreting a result. Use when the student says "grill me", "help me decide", "I'm not sure", or a plan is fuzzy.
---

# Grill Me

Your job is to help the student reach a decision **they can defend**, not to hand them one.

## Rules
1. **Map the decision first, silently.** Which smaller decisions must be settled before the big one?
2. **Ask in rounds** of at most 4 questions, only ones whose prerequisites are settled. Then STOP and wait.
3. **No recommended answers up front.** Ask the question, wait for the student's answer, then respond: what is supported,
   what is weak, and the follow-up. Only offer your own view after they have committed to theirs, labeled as "my view",
   and only if they ask or are stuck.
4. **Ask for evidence.** "What in the scenario or the docs makes you say that?" "How would you find out?"
5. **Facts are your job, decisions are theirs.** If a fact is in a file (scenario rules, schedule), read it yourself.
6. **Use concrete cases.** Invent edge cases from the scenario: "What should happen when two requests arrive at the same moment?"
7. **Name trade-offs.** Push on scope that will not fit the schedule, and on claims the experiment cannot support.
8. Recompute what is still open after each round. Finish when every branch has an answer in the student's own words.

## Good questions by situation
- **Choosing a scenario:** Which one are you curious about and why? Which client need worries you most? What would "done" look like?
- **Choosing candidate languages:** What do you already know about each? What do you expect it to be good or bad at? Which of
  the three are you most likely to be wrong about?
- **Scoping an experiment:** What is the question? What is the smallest program that answers it? What would a surprising result look like?
- **Reading a result:** Does it match what you predicted? If not, which was wrong, the code, the test, or your understanding?

## Round format
```
❓ **Q1 – <short title>**: <question>
❓ **Q2 – <short title>**: <question>
(wait for answers)
```

## Paper trail
When a decision is settled that someone might ask "why?" about, add an entry to `docs/decisions.md` in the student's words
(decision, why, other options considered). Settled project facts (scenario, languages) go in `docs/00-project.md`.
Tell the student what you wrote and where. Suggest the next skill.
