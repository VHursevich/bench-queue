# Bench queue

Three repair jobs arrive at minutes 0, 0 and 1. Their durations are 6, 2 and 4 minutes. With two benches, the third job goes to bench 1 at minute 2.

```rust
let plan = bench_queue::schedule(2, &[(0,6),(0,2),(1,4)]).unwrap();
assert_eq!(plan[2].start, 2);
```

Jobs must arrive in nondecreasing order. The earliest available bench wins, then the lower index breaks ties. The min-heap holds one entry per bench. A job never interrupts another job. This models a shared waiting line with deterministic service times.

Run `cargo test`. The library uses the Rust 2021 edition.
