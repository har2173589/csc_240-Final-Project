# 👋 Start Here — CSC240AA Final Project Starter Packet

This folder is your project repository. You will put your project on GitHub, and that is how you submit your experiments.
Everything here is set up for you:
- **`docs/`**: your documents (project info, comparison, coverage check, activity logs, evaluation, demo outline).
  Anything marked `TODO` is for you to fill in.
- **`experiments/`**: one folder per experiment, with a README template.
- **`CLAUDE.md` and `.claude/`**: only for students who choose to use Claude Code. If you don't, ignore them.

## Step 1: Put your project on GitHub (everyone)
1. Make a free account at https://github.com if you do not have one.
2. Install **Git** (https://git-scm.com) and the **GitHub CLI** (https://cli.github.com).
3. In a terminal inside this folder, run these one at a time:
```
gh auth login
git init -b main
git add .
git commit -m "Start project from starter packet"
gh repo create csc240-final-project --public --source=. --remote=origin --push
```
4. `gh auth login` asks you to choose GitHub.com, HTTPS, and to log in with a web browser. Follow the prompts.
5. Copy the repo URL into `docs/00-project.md`, and submit it on Canvas when asked. The repo must be **public**.

Using Claude Code instead? Type `claude`, then `/setup-repo`, and it walks you through the same steps.

## Saving your work to GitHub (the loop you will repeat)
```
git add .
git commit -m "what you changed, in a few words"
git push
```
At milestones, add a **tag** so your instructor can see what you had on the due date:
```
git tag plan          # Thu Dec 3: maps, comparison, coverage, experiment plans
git push origin plan
```
Use `results` for Tue Dec 8 and `final` for Thu Dec 10.

## Where things go
```
docs/00-project.md        scenario, three languages, chosen language, repo link
docs/maps/                your three learning maps
docs/comparison.md        language comparison and your choice
docs/coverage.md          which experiment tests which requirement
docs/activity-logs/       one Activity Log per experiment
docs/evaluation.md        results, what you learned, your recommendation
docs/demo.md              demo outline
docs/ai-log.md            only if you use AI
experiments/              one folder per experiment: code + README with run instructions and results
```

## If you use Claude Code (optional)
Open a terminal in this folder, type `claude`, and use these. The first time, Claude asks whether you trust this folder. Choose **yes** (the packet's settings only load after that). Claude is set up as a coach: it asks for your thinking
first and will not write your maps, comparison, evaluation, or recommendation.
```
/setup-repo → /grill-me → /learning-map (once per language) → /compare-languages → /setup-language
   → /plan-experiments → repeat: /build-experiment → /checkpoint → /clear
   → /evaluate → /demo-prep
Anytime: /whats-next (where am I?) · /grill-me (stuck on a decision) · /explain-it (understand code)
```
Three habits: one task per chat (then `/checkpoint` and `/clear`); never keep code you cannot explain; verify what any
AI tells you against the official docs. If you use AI, fill in `docs/ai-log.md`.
