# Bench queue

Sixteen bicycle repairs arrive over 46 minutes. How many benches keep the 95th percentile of waiting times at ten minutes or less? Would working on the shortest repair first help?

Replay the [repair log](examples/repairs.tsv) with up to five benches and inspect the [staffing table](examples/staffing.tsv).

    cargo run --quiet -- sweep 5 10 < examples/repairs.tsv

With three benches the policies split.

| Dispatch rule | Mean wait | p95 wait | Late repairs | Worst delay |
|---|---:|---:|---:|---:|
| Arrival order | 2.94 | 10 | 2 | 3 |
| Shortest repair | 2.62 | 11 | 1 | 2 |
| Earliest due time | 2.94 | 10 | 0 | 0 |

Shortest first has the lowest average and misses the target by one minute. For this particular log, earliest due time meets the target and finishes every repair by its deadline. With only 16 observations the nearest-rank p95 is the maximum. Use a longer log to study a tail percentile.

## Follow one ticket

    cargo run --quiet -- plan 3 deadline < examples/repairs.tsv

The [dispatch sheet](examples/assignments.tsv) lists jobs in start order. The brake arrives at minute 4 and the tube at minute 6. At minute 8 the first bench becomes free. The tube is due two minutes earlier so it starts first. Its three-minute job leaves enough time to finish the brake at minute 19.

## Try another log

Give each ticket four whitespace-separated fields. Blank lines and lines beginning with `#` are ignored.

    # ticket    arrival    duration    due
    lamp        0          8           35
    rack        2          15          45
    brake       4          8           20

Use unique labels up to 40 ASCII letters, digits, hyphens or underscores, starting with a letter or digit. Times are unsigned whole minutes. Arrival and due are on the same clock. Rows must be in arrival order, durations positive and deadlines no earlier than arrival.

- `plan BENCHES POLICY` dispatches with `fifo`, `shortest` or `deadline`. The output uses one-based bench numbers. Jobs already underway run to completion. Arrivals exactly at a release time enter the decision. Equal priorities follow file order. The longest idle bench wins, then the lower index.
- `sweep MAX_BENCHES WAIT_GOAL` evaluates all three policies at each staffing level from 1 through MAX_BENCHES (up to 64). Waiting time ends at service start. A job that starts immediately never enters the peak queue count. A repair is late only if it finishes past its due time. Busy percentage measures service minutes against total bench minutes from the first arrival through the last completion.
- Both commands write TSV and exit 2 on invalid input. A missed wait goal is an observation in the table. Durations are assumed known, all benches can perform every repair, and there are no breaks or setup times.

The Rust library keeps the smaller `bench_queue::schedule` FIFO interface alongside `dispatch::dispatch` for jobs with deadlines. Both return assignments in input order with zero-based bench numbers. Run `cargo test --locked` for ties, overlapping repairs, overflow and reproducible sample results.
