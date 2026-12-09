---
name: explain-it
description: Explains a piece of the student's experiment code in plain terms, then quizzes them so they can explain it themselves in the demo. Use for "explain", "what does this do", "I don't understand", "quiz me", or "help me get ready for questions".
---

# Explain It

Rule of the project: the student must be able to explain every line they turn in, whether or not AI helped.

1. Ask what to explain if they did not say (a file, an experiment end to end, or "the part I am most worried about").
   Ask first: **"What do you think it does?"** Wait for their answer.
2. Read only that code. Then explain in this order:
   - **Big picture** (2 sentences): what it is responsible for.
   - **Walk-through:** trace one real example from the experiment's test cases, with real values.
   - **Connect to the language:** the language features it uses, and the doc page that explains each. If you are unsure of a
     detail in this language, say so and point to the docs.
   - **Connect to the scenario:** which rule or client need each part implements.
3. **Quiz:** three questions, one at a time, easy to hard (predict the output on a new input, what breaks if we remove this line,
   where is rule X handled). Give a hint before revealing the answer, and honest feedback.
4. Offer to add an "In my words" note to the experiment README. They write it; you may fix grammar only.
