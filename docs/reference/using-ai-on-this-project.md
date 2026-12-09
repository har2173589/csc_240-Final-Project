# Using AI on This Project

AI tools (Claude, ChatGPT, Copilot, Gemini, and others) are **optional** on this project. If you use them, use them the way a good researcher would: to speed up *finding and understanding*, never to replace *judging and deciding*. This page shows how. Also follow the course syllabus policy on AI and collaboration.

> **The rule of thumb:** AI can help you learn the language. It cannot be your source, your evidence, or your recommendation.

## Why this project is a good place to practice
You are researching languages you do not know yet, so you cannot easily spot a wrong answer. AI tools are **most likely to be confidently wrong about less common languages, version differences, and exact syntax.** Learning to catch that is a real professional skill, and it is part of what this project grades.

## Three habits
1. **Verify against a primary source.** Official documentation, the language's own tutorial, or running the code. Anything an AI tells you goes in your map only after you checked it, and the *source you checked* goes in your map, not "ChatGPT."
2. **Decide before you ask.** Write your expected results, your comparison criteria, and your hypothesis *first*. Then use AI to challenge them. If you ask first, you will anchor on its answer.
3. **Log it.** Keep a short AI log (`docs/ai-log.md` in the starter packet): what you asked, what you got, what you checked, what you kept or changed. A few lines per use is enough.

## How to use it at each stage
| Stage | Good uses | Not a good use |
|---|---|---|
| **Learning maps (Dec 1–3)** | Ask for a plain-language explanation of a term you hit in the docs. Ask "how does X in Java map to the closest idea in this language, and where does the analogy break?" then check the docs. Ask it to quiz you on your own notes. | Pasting the six steps and asking it to fill in a map. You would not know what is wrong or missing. |
| **Comparison and test plan (Dec 3)** | Ask it to poke holes in your comparison: "What scenario need am I ignoring?" Ask whether your experiment scope is too big. | Asking "which language should I pick?" The decision and the reasons must be yours. |
| **Experiments (by Dec 8)** | Implement the scenario with AI help: have it draft pieces, explain errors, and suggest extra edge cases. Ask it to explain generated code line by line, then check that explanation by running it. | Accepting code without tests of your own. Write test inputs and expected results *first*. If you cannot explain every line, you cannot demo it, and Q&A will show it. |
| **Evaluation (Dec 8)** | Ask for questions a skeptical reviewer would ask about your conclusions. Ask whether your claim goes beyond what you tested. Note whether the language was easy for you, or only easy for your AI tool (AI is usually stronger in popular languages). | Writing your evaluation. It does not know what *you* observed. |
| **Demo prep (Dec 8–10)** | Practice Q&A: have it ask you hard questions about your code and answer out loud. | Scripting what you will say. |

## Prompts to try
Replace the bracketed parts.
- *Learn:* "I know Java. Explain [feature] in [language] using a Java comparison. Then tell me where the comparison is misleading. Name the official doc page I should check."
- *Check yourself:* "Here are my notes on how [language] runs. Do not rewrite them. List anything that looks wrong or that I should verify, and say how confident you are."
- *Debug without handing over the answer:* "Here is my code and the error. Explain what the error means and give me a hint. Do not paste a fixed version."
- *Test ideas:* "Here are my test cases for [scenario]. What boundary or invalid cases am I missing?"
- *Quiz me:* "Ask me five questions about my experiment one at a time, wait for my answer, and tell me what I got wrong."

## Catch it being wrong
Pick one fact the AI told you about your language and **test it** (run a snippet, or find it in the docs). Write the result in your AI log. If it was wrong, that makes good material for your evaluation and demo: "what the AI said, what was true, how I found out."

## If you use AI: solve the whole scenario
Without AI, a smaller set of experiments is fine. With AI, the bar is higher: **try to implement every rule and client need in your scenario**, not just a slice. AI makes that realistic, so it is the expectation. To keep it your own learning:
- **Write the tests and expected results first**, from the scenario's rules, before you ask AI for any code. Include the boundary and invalid cases.
- **Let the tests judge the code.** A result only counts as evidence once you have run it and compared it to what you expected.
- **Understand it.** Read every part. Be ready to explain how the language handles each rule and where the code was hard to get right.
- **Still evaluate the language, not the AI.** Your recommendation is about whether the language suits the scenario. Note where the language helped or got in the way of the AI-written code and your own reading of it.

## What to turn in
- If you used AI, include your **AI log** with your Dec 8 submission. "I did not use AI" is a perfectly good log.
- Your maps, comparison, evaluation, and recommendation must be **in your own words and your own judgment.** You will be asked to explain any code and any claim in Q&A, whether or not AI helped.

## Starter packet
Everyone downloads the starter packet from Canvas Files. It sets up the GitHub repo you will use to submit your experiments, and it has templates for your project documents. You do not need AI to use it.

If you want to use Claude Code, the packet also includes skills (slash commands) that coach you through the project. Claude acts as a coach: it asks for your thinking first, points you to the official docs, and will not write your learning maps, comparison, evaluation, or recommendation. Any other AI tool works too. You can paste the rules from `CLAUDE.md` at the start of a chat.
