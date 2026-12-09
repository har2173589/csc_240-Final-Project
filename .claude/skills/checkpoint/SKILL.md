---
name: checkpoint
description: End-of-task save point. Offers an AI-log entry, commits with a clear message, pushes to GitHub, optionally tags a milestone, then tells the student to /clear. Use for "checkpoint", "save my work", "commit", "push", "I'm done for today".
---

# Checkpoint

1. **See what changed:** `git status --short` and `git diff --stat` (not full diffs, to save usage).
   If nothing changed, say so and skip to step 5.
2. **Check what is about to be saved.** No secrets, no build output, no large files that are not part of the project.
   If something looks wrong, fix `.gitignore` or unstage it with the student.
3. **AI log (only if AI was used this session):** offer a draft entry for `docs/ai-log.md` (date, tool, what was asked, what was
   checked against docs or code, what was kept or changed). Ask ONE question: "Anything to correct about this?" Never invent
   entries. Skip this step if no AI help was used, and never write one for work the student did alone.
4. **Commit:** `git add .` then `git commit -m "<message>"`. Present-tense, specific: "Add conflict check experiment with tests",
   not "updates".
5. **Push:** `git push` (first push on a new branch: `git push -u origin main`). If it fails, explain the error plainly and fix it
   with the student. Never force-push.
6. **Milestone tag (only when a milestone is done):** ask if this completes a milestone. If yes: `git tag <name>` then
   `git push origin <name>`. Names: `plan` (Dec 3), `results` (Dec 8), `final` (Dec 10). If the tag exists, ask before moving it
   (`git tag -f <name>` + `git push origin <name> --force` is the ONLY allowed force, and only for tags).
7. Print the repo URL (`gh repo view --json url`) and say: "Saved ✅. Type `/clear` to start a fresh chat for your next task."
