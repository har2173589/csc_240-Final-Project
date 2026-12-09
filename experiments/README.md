# Experiments

One folder per experiment, for example `experiments/exp1-<name>/`. Each folder holds:
- your code,
- a `README.md` with the question it answers, how to run it, and a table of expected vs. actual results.

Use `experiments/_experiment-template/README.md` as the starting point.

- **Build output** (compiled programs and so on) goes in an `out/` folder. Git ignores `out/`, so it never gets committed.
- **Sharing code between experiments** is fine. Say so in the README and make the run command work from the experiment's folder (for example `swiftc ../exp1-name/Rules.swift main.swift`). Someone should be able to run each experiment by following its README alone.
