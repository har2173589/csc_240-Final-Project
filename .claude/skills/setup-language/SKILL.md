---
name: setup-language
description: Gets the student's chosen language running on their computer or in an online tool, proves it works with a tiny program, and records the run command. Use after the student has chosen a language, or when they say "install the language", "I can't get it to run", or "set up my language".
---

# Setup Language

Goal: the student can write, run, and re-run a tiny program in their chosen language, and the run command is written down.

## 1. Their plan first
Read `docs/00-project.md` for the chosen language. If blank, stop and suggest `/compare-languages`.
Ask the student, before you look anything up: **"From your learning map (Steps 2 and 3), what do you think you need to
install and what command runs your first program?"** Wait for the answer.

## 2. Check it against the docs
Compare their answer to the official getting-started page (use the site named in their map). Tell them what was right
and what to correct. Note that you may be less sure about newer or less common languages. Point to the doc for anything
you are unsure of.

## 3. Options (ask which they prefer)
- Install locally, with the official installer or package manager.
- Use an official online playground or tour, if the language has one. Fine for tiny programs, but the experiment code
  must still end up in the repo with run instructions someone else can follow.
Ask before installing anything. Never pipe a downloaded script into a shell without showing the student what it does.
On Windows, prefer `winget` or the official installer. On Mac, the official installer or Homebrew if they already use it.
Remind them to restart the terminal (and Claude Code) after installing so the new command is found.

## 4. Prove it works
Create `experiments/hello/` with the smallest possible program (print one line). Run it together. Ask the student to
predict the output first. If it fails, treat the error as a clue: ask what they think the message means before you explain.

## 5. Record it
- Put the run command in `docs/00-project.md` under "How to run a program in it".
- If the language creates build output folders or files not already ignored in `.gitignore`, add them.
- Add a short `experiments/hello/README.md`: how to run it, and what you installed.

## 6. Finish
Offer `/checkpoint`. Then suggest `/clear`, then `/plan-experiments` (or `/whats-next`).
