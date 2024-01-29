pub mod dispatch;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
#[derive(Debug, PartialEq, Eq)]
pub struct Assignment {
    pub bench: usize,
    pub start: u64,
    pub finish: u64,
}
pub fn schedule(count: usize, jobs: &[(u64, u64)]) -> Result<Vec<Assignment>, &'static str> {
    if count == 0 || count > 100000 {
        return Err("bench count outside 1..100000");
    }
    if jobs.windows(2).any(|p| p[0].0 > p[1].0) {
        return Err("jobs are out of order");
    }
    let mut heap: BinaryHeap<_> = (0..count).map(|id| Reverse((0u64, id))).collect();
    let mut output = Vec::with_capacity(jobs.len());
    for &(at, duration) in jobs {
        let Reverse((available, bench)) = heap.pop().unwrap();
        let start = available.max(at);
        let finish = start.checked_add(duration).ok_or("time overflow")?;
        heap.push(Reverse((finish, bench)));
        output.push(Assignment {
            bench,
            start,
            finish,
        });
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waiting() {
        let a = schedule(2, &[(0, 6), (0, 2), (1, 4), (9, 2)]).unwrap();
        assert_eq!(
            a[2],
            Assignment {
                bench: 1,
                start: 2,
                finish: 6
            }
        );
        assert_eq!(a[3].bench, 0);
        assert_eq!(a[3].start, 9);
    }
    #[test]
    fn errors() {
        assert!(schedule(0, &[]).is_err());
        assert!(schedule(1, &[(u64::MAX, 1)]).is_err());
        assert!(schedule(1, &[(2, 1), (1, 3)]).is_err());
    }
}
