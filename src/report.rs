use bench_queue::dispatch::{dispatch, Job, Policy, POLICIES};
use std::collections::HashSet;
use std::fmt::Write;

pub struct Work {
    ids: Vec<String>,
    jobs: Vec<Job>,
}

impl Work {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut ids = Vec::new();
        let mut jobs = Vec::new();
        let mut used = HashSet::new();
        for (i, row) in text.lines().enumerate() {
            let row = row.trim();
            if row.is_empty() || row.starts_with('#') {
                continue;
            }
            let fail = |reason: &str| format!("line {}: {reason}", i + 1);
            let mut fields = row.split_whitespace();
            let id = fields.next().unwrap();
            if id.len() > 40
                || !id.as_bytes()[0].is_ascii_alphanumeric()
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
            {
                return Err(fail("invalid ticket identifier"));
            }
            if !used.insert(id) {
                return Err(fail("repeated ticket"));
            }
            let mut number = || {
                fields
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .ok_or_else(|| fail("expected id arrival duration due"))
            };
            let job = Job {
                at: number()?,
                length: number()?,
                due: number()?,
            };
            if fields.next().is_some() {
                return Err(fail("extra fields"));
            }
            if job.length == 0 || job.due < job.at {
                return Err(fail("duration is zero or due before arrival"));
            }
            if jobs.last().is_some_and(|j: &Job| j.at > job.at) {
                return Err(fail("arrival went backwards"));
            }
            jobs.push(job);
            ids.push(id.to_owned());
        }
        if jobs.is_empty() {
            return Err("empty repair log".into());
        }
        Ok(Self { ids, jobs })
    }

    pub fn plan(&self, count: usize, policy: Policy) -> Result<String, String> {
        let mut out = String::from("ticket\tbench\tarrival\tstart\tfinish\twait\tlate_by\n");
        let jobs = &self.jobs;
        let assignments = dispatch(count, jobs, policy)?;
        let mut order: Vec<_> = (0..jobs.len()).collect();
        order.sort_by_key(|&i| (assignments[i].start, assignments[i].bench));
        for i in order {
            let j = jobs[i];
            let a = &assignments[i];
            writeln!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                self.ids[i],
                a.bench + 1,
                j.at,
                a.start,
                a.finish,
                a.start - j.at,
                a.finish.saturating_sub(j.due)
            )
            .unwrap();
        }
        Ok(out)
    }

    pub fn sweep(&self, max: usize, goal: u64) -> Result<String, String> {
        if !(1..=64).contains(&max) {
            return Err("sweep needs 1..64 benches".into());
        }
        let mut out = String::from(
            "benches\tpolicy\tmean_wait\tp95_wait\tpeak_queue\tlate\tmax_delay\tbusy_pct\tgoal\n",
        );
        for count in 1..=max {
            for policy in POLICIES {
                let plan = dispatch(count, &self.jobs, policy)?;
                let mut waits = Vec::with_capacity(plan.len());
                let mut events = vec![];
                let mut late = 0;
                let mut delay = 0;
                let mut service = 0u128;
                let mut last = 0;
                for (j, a) in self.jobs.iter().zip(&plan) {
                    waits.push(a.start - j.at);
                    if j.at < a.start {
                        events.push((j.at, 1i64));
                        events.push((a.start, -1));
                    }
                    if a.finish > j.due {
                        late += 1;
                        delay = delay.max(a.finish - j.due)
                    }
                    last = last.max(a.finish);
                    service += j.length as u128;
                }
                waits.sort_unstable();
                let p95 = waits[(waits.len() * 95 - 1) / 100];
                let mean =
                    waits.iter().map(|&v| v as u128).sum::<u128>() as f64 / waits.len() as f64;
                let busy = 100.0 * service as f64 / (last - self.jobs[0].at) as f64 / count as f64;
                // At a shared timestamp, remove starts before adding
                // arrivals. A job that starts immediately never queues.
                events.sort_unstable();
                let mut active = 0;
                let mut peak = 0;
                for (_, change) in events {
                    active += change;
                    peak = peak.max(active);
                }
                let goal = if p95 <= goal { "met" } else { "miss" };
                writeln!(
                    out,
                    "{count}\t{}\t{mean:.2}\t{p95}\t{peak}\t{late}\t{delay}\t{busy:.1}\t{goal}",
                    policy.label()
                )
                .unwrap();
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_wait_at_boundary() {
        let w = Work::parse("A 0 2 2\nB 2 3 5").unwrap();
        assert_eq!(
            w.sweep(1, 0).unwrap().lines().nth(1).unwrap(),
            "1\tfifo\t0.00\t0\t0\t0\t0\t100.0\tmet"
        );
    }
    #[test]
    fn queue_wait_and_tardiness() {
        let w = Work::parse("A 0 3 3\nB 1 4 5\nC 3 6 9").unwrap();
        assert_eq!(
            w.sweep(1, 3).unwrap().lines().nth(1).unwrap(),
            "1\tfifo\t2.00\t4\t1\t2\t4\t100.0\tmiss"
        );
    }
    #[test]
    fn invalid_input() {
        for value in [
            "",
            "A 0 1 1\nA 1 2 3",
            "=a 0 2 3",
            "A 2 1 3\nB 0 1 3",
            "A 0 1 2 x",
            "A 0 0 1",
            "X 0 bad 1",
        ] {
            assert!(Work::parse(value).is_err());
        }
    }
}
