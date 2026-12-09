# How to Design Your Experiments

An experiment is a small program, or a small piece of one, that answers one question about how your chosen language handles part of your scenario. You design them yourself. Together they must test the scenario's main requirements.

## Start from the requirements
The **Client needs** and **Rules** under your scenario (see the **Scenarios** page) are its *main requirements*. Your experiments must exercise every one of them.

## Plan at least two experiments
- Split the scenario into small pieces. For example, one experiment per group of rules, or one per client need.
- Each experiment should be a small program or function you can run on its own.
- Each one answers one question, such as "Can I express rule X clearly, and does it behave correctly on bad input?"
- In-memory sample data and plain text output are fine.

## Make a coverage check
List every rule and client need, and next to each one write which experiment tests it. If a requirement has no experiment, add one or widen an existing one.

| Requirement | Experiment | Test case(s) |
|---|---|---|
|  |  |  |

## Write the tests before you run anything
For each experiment, write the test inputs and the results you expect *before* you run it. Include:
- a normal case,
- a boundary or near-miss case, and
- an invalid or conflicting case.

Then run it and record what actually happened next to what you expected.

> **If you use AI, aim for the whole scenario.** AI makes it realistic to implement every rule and client need, so that is the expectation. Write your tests first and be able to explain how it works. Without AI, a smaller set of experiments that still covers the main requirements is fine. Say what you did not get to.

## Turn it in with your Activity Log and GitHub
Your experiment code goes in your GitHub repo, one folder per experiment, with run instructions and results. The starter packet sets up the repo and the folders. Submit your repo link on Canvas.

Use the Activity Log you have been using in class, with **one log per experiment**. Title each one **[Language] Activity Log [#]: [Experiment name]**.

- **Plan (due Thursday, December 3):** In Notes, write the question your experiment answers, what you will implement, which requirements it covers, and your test cases with the expected results you wrote first. Include your coverage check.
- **Results (due Tuesday, December 8):** Add your code or a link to it, how to run it, the actual results next to the expected ones, errors, and sources. Then answer the Debrief questions, and say what you tested and what you did not.
