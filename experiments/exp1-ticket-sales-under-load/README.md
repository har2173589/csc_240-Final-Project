# Experiment 1: Ticket sales under load

**Question it answers:** Can Rust process concurrent ticket requests without overselling seats, and how does execution time change as the number of requests increases?

**Requirements it covers:** Valid quantities are 1 through 4; a purchase succeeds only when its full quantity remains; concurrent requests never oversell; sold seats plus remaining seats equals capacity; each request reports an outcome.

## How to run

Start in this experiment folder:

```sh
mkdir -p out
rustc -O ticket_experiments.rs -o out/ticket_experiments
./out/ticket_experiments correctness
./out/ticket_experiments performance
```

The complete recorded terminal output, system information, errors, and detailed comparison are in `results.txt`.

## Results

| Case | Input | Expected | Actual | Match? |
|---|---|---|---|---|
| In-order requests | Capacity 10; quantities 4, 4, 3, 2, 1, 0, 5 | Required statuses and 0 remaining | Required statuses and 0 remaining | Yes |
| One-seat rush | Capacity 100; 1,000 requests; 100 runs | 100 confirmed, 900 rejected, 0 remaining every run | 100/100 passed; mean 0.261 ms | Yes |
| Two-seat rush | Capacity 50; 200 requests; 100 runs | 25 confirmed, 175 rejected, 0 remaining every run | 100/100 passed; mean 0.173 ms | Yes |
| Mixed quantities | Capacity 53; 200 requests; 100 runs | Ticket-count invariants hold every run | 100/100 invariant checks passed | Yes |
| Performance | 100, 1,000, 5,000, and 10,000 requests; 10 runs each | Correct counts in all runs; no timing threshold specified | 10/10 passed at every size | Yes |

## Unresolved errors and what remains untested

The first setup attempts failed because Rust was not installed and then because the isolated toolchain path was not set. Both environment errors were corrected before the recorded successful run. The successful compilation and both experiment modes had no compiler errors, panics, or assertion failures. The experiment does not test distributed sales across multiple processes or machines.
