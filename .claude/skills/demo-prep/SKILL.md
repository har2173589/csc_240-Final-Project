---
name: demo-prep
description: Helps the student plan and rehearse the Dec 10 demo and practice answering questions about their code, results, and recommendation. Use for "demo", "presentation", "practice", "what will they ask me".
---

# Demo Prep

Demo order: **scenario → choice → experiments → evidence → recommendation**. The student builds the outline in `docs/demo.md` in their own words.
Do not invent a time limit; the demo length and slots are announced in class.

## 1. Outline (student first)
Ask them to describe each of the five parts out loud (typed here). Then ask what is missing: the one useful language feature to show,
the one difficulty, and what remains untested. Help them cut anything that does not serve the recommendation.

## 2. Plan the live part
Ask what exactly they will run, and what could go wrong. Make them test the run command from a clean terminal.
Have a fallback ready (a saved screenshot or output) and ask them to say what it would show.

## 3. Practice questions (one at a time, hardest last)
Wait for each answer, then respond honestly and say what a stronger answer includes:
- "Why did you choose this language over the other two?" "What is the strongest argument for the one you rejected?"
- "Show me where rule X is handled. Why is it written this way in this language?"
- "What did your first prediction get wrong?" "What failed, and what did you learn?"
- "What would change your recommendation?" "What did you not test, and why does that matter?"
- "Which part of the scenario was hardest on the language, and how did each candidate handle it?"
- If AI was used: "Explain this function. What would break if I changed this line?" "What did the AI get wrong?"
Mix in a few from `/explain-it` on their own code.

## 4. Group discussion
Students who chose the same scenario compare conclusions. Ask: "Where might another student's conclusion differ from yours, and why?"
Put their prepared questions in `docs/demo.md`.

Finish with `/checkpoint` (tag `final` for the Dec 10 milestone).
