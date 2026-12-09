---
name: setup-repo
description: First-time setup. Checks that Git and the GitHub CLI are installed and logged in, then turns this folder into a Git repository and publishes it as a PUBLIC GitHub repo. Use when the student says "setup repo", "set up github", "connect to github", or is starting the project.
---

# Setup Repo

The student may be new to Git. Go one step at a time, explain each step in one sentence, and check that each step
worked before moving on. Detect the OS first (`uname -s`; on Windows you are in Git Bash).

## Step 1: Check the tools
Run these and report a ✅/❌ checklist:
- `git --version`
- `gh --version`
- `gh auth status`

For anything missing, give the exact install step and stop until it is done:
| Missing | Windows | Mac |
|---|---|---|
| Git | `winget install --id Git.Git -e` | `xcode-select --install` |
| GitHub CLI | `winget install --id GitHub.cli -e` | Download the macOS installer from https://cli.github.com |

You may run the `winget` commands if they say yes. After installing, they must restart the terminal and Claude Code
(`/exit`, then `claude`) so the new commands are found. Do not install anything without asking.

## Step 2: Log in to GitHub (the student does this part)
If `gh auth status` says not logged in, tell them:
> Open a **second** terminal window (leave Claude running) and type: `gh auth login`
> Choose: **GitHub.com** → **HTTPS** → **Yes** (authenticate Git) → **Login with a web browser**.
> Copy the code it shows, press Enter, paste the code in the browser, and approve. Come back and say "done".

No GitHub account? Tell them to sign up at https://github.com first, with a username they would be fine showing an employer.
Then re-run `gh auth status` to confirm.
Also run `gh config get git_protocol`. If it says `ssh`, pushes need an SSH key, which most students have not set up. Explain that and, with their OK, run `gh config set git_protocol https` followed by `gh auth setup-git` so pushes use their web login.

## Step 3: Set their Git identity (privately)
Check `git config --global user.name`. If empty, ask for the name they want on their commits. For the email, use their
GitHub no-reply address so their real email is not public:
`gh api user --jq '"\(.id)+\(.login)@users.noreply.github.com"'`
Then set both with `git config --global user.name "..."` and `git config --global user.email "..."`.

## Step 4: Create the local repo
- If `.git` already exists, skip `git init` and say so. Otherwise `git init -b main`.
- Make sure `.gitignore` exists (it ships with the packet).
- `git add .` then `git commit -m "Start project from CSC240 starter packet"`.
Explain: "A commit is a saved snapshot you can always return to."

## Step 5: Publish to GitHub
Ask what to name the repo. Recommend `csc240-final-project` (lowercase, dashes, no spaces).
Run: `gh repo create <name> --public --source=. --remote=origin --push`
The repo must be **public** because the instructor grades from it. If the name is taken, suggest `<name>-<username>`.

## Step 6: Confirm and teach the loop
- Print the URL with `gh repo view --json url`.
- Offer to write it into `docs/00-project.md` under "Repo link".
- Teach the 3-command loop (or let `/checkpoint` do it): `git add .` → `git commit -m "what changed"` → `git push`.
- Explain tags in one sentence: milestones `plan` (Dec 3), `results` (Dec 8), and `final` (Dec 10) are marked so the instructor can see what existed on the due date.

Finish with: "Setup done ✅. Submit your repo link on Canvas when asked. Next: type `/clear`, then `/whats-next`."
