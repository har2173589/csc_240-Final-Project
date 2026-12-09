---
name: whats-next
description: Shows where the student is in the project, what is done and what is missing, compared with the schedule, and names the single next step and skill. Use for "what's next", "where am I", "what should I do", "am I on track", or when the student seems lost.
---

# What's Next

Track progress by **reading the repo**, not by keeping a separate file. Keep it cheap: check files and git, do not read whole documents.

## 1. Gather (quietly)
- Today's date (`date`) and the schedule from `docs/reference/project-overview.md` (Dec 1, 3, 8, 10).
- `git status --short`, `git log --oneline -5`, `git tag`, `git remote -v`.
- A document counts as **not started** if it still contains the word `TODO` (use `grep -c TODO <file>`).
- Count files in `docs/maps/` (not README), `docs/activity-logs/` (not README or `_template.md`), and folders in `experiments/`
  (not `hello` or the template).

## 2. Build the checklist
Show it as ✅ done · 🟡 started (still has TODO) · ⬜ not started, grouped by due date:

**By Thu Dec 3 (tag `plan`)**
- Repo on GitHub, link in `docs/00-project.md`
- Scenario and three languages in `docs/00-project.md`
- Three learning maps in `docs/maps/`
- `docs/comparison.md` filled, with a choice
- Chosen language runs: the run command is recorded in `docs/00-project.md`, and `experiments/hello/` exists **or** an experiment already has a filled results table
- `docs/coverage.md` filled, with at least two experiments
- One activity log (plan section) per experiment
- Tag `plan` pushed

**By Tue Dec 8 (tag `results`)**
- Each experiment has code, run instructions, and an expected-vs-actual table in its README
- Activity logs: results and debrief filled
- `docs/evaluation.md` filled
- `docs/ai-log.md`: if `docs/00-project.md` says AI was used, it has entries; if not, it just says "I did not use AI." Ignore the AI-only parts of other files (they do not use `TODO`)
- Tag `results` pushed

**By Thu Dec 10 (tag `final`)**
- `docs/demo.md` outline and practice
- Everything pushed; tag `final` pushed

## 3. Say where they are
In 2 or 3 sentences: which stage they are in, whether they are ahead, on track, or behind for **today's date** (be kind and
specific), and anything uncommitted or unpushed.

## 4. Give ONE next step
Name the single most useful next action and the exact skill to run, using this order:
1. No repo → `/setup-repo`. 2. No scenario/languages → `/grill-me`. 3. Maps missing → `/learning-map` (one language per chat). 4. No comparison → `/compare-languages`. 5. Language not running → `/setup-language`.
6. No coverage check → `/plan-experiments`. 7. Experiments unfinished → `/build-experiment`.
8. Results but no evaluation → `/evaluate`. 9. No demo outline → `/demo-prep`. 10. Uncommitted work → `/checkpoint`.

## 5. If they are behind
Suggest what to shrink, never what to hide: fewer or smaller experiments, a narrower scope, or an honest "not tested".
The coverage check and the evaluation of what was and was not tested must stay. Do not suggest skipping verification.
End with the one next step, and remind them that one task per chat is faster (`/clear` between tasks).
