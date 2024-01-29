//! Non-preemptive dispatch with one shared ready queue.
use super::Assignment;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, Debug)]
pub struct Job {
    pub at: u64,
    pub length: u64,
    pub due: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Policy {
    Fifo,
    Shortest,
    Deadline,
}

impl Policy {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fifo => "fifo",
            Self::Shortest => "shortest",
            Self::Deadline => "deadline",
        }
    }
    fn priority(self, job: &Job) -> u64 {
        match self {
            Self::Fifo => job.at,
            Self::Shortest => job.length,
            Self::Deadline => job.due,
        }
    }
}
pub const POLICIES: [Policy; 3] = [Policy::Fifo, Policy::Shortest, Policy::Deadline];

/// Returns assignments in input order. Once a bench is free, all jobs that
/// have arrived at that moment participate in the dispatch decision.
pub fn dispatch(
    count: usize,
    jobs: &[Job],
    policy: Policy,
) -> Result<Vec<Assignment>, &'static str> {
    if !(1..=100_000).contains(&count) {
        return Err("bench count outside 1..100000");
    }
    if jobs.windows(2).any(|p| p[0].at > p[1].at) {
        return Err("jobs are out of order");
    }
    if jobs.iter().any(|j| j.length == 0 || j.due < j.at) {
        return Err("need positive durations and due times at or after arrival");
    }
    let mut benches: BinaryHeap<_> = (0..count).map(|id| Reverse((0u64, id))).collect();
    let mut ready = BinaryHeap::new();
    let mut output: Vec<_> = (0..jobs.len()).map(|_| None).collect();
    let mut next = 0;
    let mut now = 0;
    for _ in jobs {
        let Reverse((available, bench)) = benches.pop().unwrap();
        now = now.max(available);
        if ready.is_empty() {
            now = now.max(jobs[next].at);
        }
        while next < jobs.len() && jobs[next].at <= now {
            ready.push(Reverse((policy.priority(&jobs[next]), next)));
            next += 1;
        }
        let Reverse((_, i)) = ready.pop().unwrap();
        let start = now;
        let finish = start.checked_add(jobs[i].length).ok_or("time overflow")?;
        output[i] = Some(Assignment {
            bench,
            start,
            finish,
        });
        benches.push(Reverse((finish, bench)));
    }
    Ok(output.into_iter().map(Option::unwrap).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn jobs(list: &[(u64, u64, u64)]) -> Vec<Job> {
        list.iter()
            .map(|&(at, length, due)| Job { at, length, due })
            .collect()
    }
    #[test]
    fn no_preemption_and_boundary_arrivals() {
        let work = jobs(&[(0, 10, 12), (1, 4, 13), (10, 1, 16)]);
        let s = dispatch(1, &work, Policy::Shortest).unwrap();
        assert_eq!((s[0].start, s[1].start, s[2].start), (0, 11, 10));
        assert_eq!(dispatch(1, &work, Policy::Deadline).unwrap()[1].start, 10);
    }
    #[test]
    fn simultaneous_ties_respect_input_order() {
        let work = jobs(&[(20, 4, 30), (20, 4, 30), (20, 4, 30)]);
        for p in POLICIES {
            let s = dispatch(2, &work, p).unwrap();
            assert_eq!(s[0].bench, 0);
            assert_eq!(s[1].bench, 1);
            assert_eq!(s[2].start, 24);
        }
    }
    #[test]
    fn invalid_and_overflow() {
        for work in [
            jobs(&[(0, 0, 1)]),
            jobs(&[(4, 1, 3)]),
            jobs(&[(2, 1, 2), (1, 1, 2)]),
            jobs(&[(u64::MAX, 1, u64::MAX)]),
        ] {
            assert!(dispatch(1, &work, Policy::Fifo).is_err());
        }
        assert!(dispatch(0, &[], Policy::Fifo).is_err());
        assert_eq!(dispatch(1, &[], Policy::Fifo).unwrap(), []);
    }
    #[test]
    fn policies_never_double_book() {
        for n in 1..=8 {
            let work: Vec<_> = (0..100)
                .map(|i| Job {
                    at: i * 7 / 3,
                    length: 1 + (i * 19 % 14),
                    due: i * 7 / 3 + 5 + i % 13,
                })
                .collect();
            for p in POLICIES {
                let s = dispatch(n, &work, p).unwrap();
                for b in 0..n {
                    let mut spans: Vec<_> = s.iter().filter(|a| a.bench == b).collect();
                    spans.sort_by_key(|a| a.start);
                    assert!(spans.windows(2).all(|pair| pair[0].finish <= pair[1].start));
                }
                for (j, a) in work.iter().zip(&s) {
                    assert!(a.start >= j.at);
                    assert_eq!(a.finish - a.start, j.length);
                }
                if p == Policy::Fifo {
                    let original: Vec<_> = work.iter().map(|j| (j.at, j.length)).collect();
                    assert_eq!(s, crate::schedule(n, &original).unwrap());
                }
            }
        }
    }
}
