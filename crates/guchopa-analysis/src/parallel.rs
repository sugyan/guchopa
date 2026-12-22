//! Work on many seeds at once, with results that do not show it.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// Calls `work` for every seed of every group on `threads` threads and
/// returns the results of each group in the order of its seeds.
///
/// A group comes with the number of its seeds, which are the numbers from
/// `first_seed` on. A free thread takes the next seed that nobody has, so
/// the order in which the calls are made depends on the machine. The
/// results do not, as long as `work` depends on its arguments alone: they
/// are put back into the order of the groups and the seeds before anyone
/// sees them.
///
/// # Panics
///
/// Panics if `work` does.
pub fn per_seed<G: Sync, T: Send>(
    threads: usize,
    first_seed: u64,
    groups: &[(G, u64)],
    work: impl Fn(&G, u64) -> T + Sync,
) -> Vec<Vec<T>> {
    let jobs: Vec<(usize, u64)> = groups
        .iter()
        .enumerate()
        .flat_map(|(group, &(_, seeds))| (0..seeds).map(move |offset| (group, offset)))
        .collect();
    let next = AtomicUsize::new(0);
    let one_thread = || {
        let mut done = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(&(group, offset)) = jobs.get(index) else {
                break done;
            };
            let seed = first_seed.wrapping_add(offset);
            done.push((index, work(&groups[group].0, seed)));
        }
    };
    let mut results: Vec<(usize, T)> = thread::scope(|scope| {
        let handles: Vec<_> = (0..threads.max(1))
            .map(|_| scope.spawn(one_thread))
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("a worker panicked"))
            .collect()
    });
    results.sort_by_key(|&(index, _)| index);

    let mut results = results.into_iter().map(|(_, result)| result);
    groups
        .iter()
        .map(|&(_, seeds)| (0..seeds).filter_map(|_| results.next()).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_results_are_in_the_order_of_the_groups_and_the_seeds() {
        let groups = [("a", 5), ("b", 0), ("c", 3)];
        let expected = vec![
            vec!["a7", "a8", "a9", "a10", "a11"],
            vec![],
            vec!["c7", "c8", "c9"],
        ];
        for threads in [1, 2, 4, 20] {
            let results = per_seed(threads, 7, &groups, |group, seed| {
                // The first seeds take the longest, so that several threads
                // finish them out of order.
                thread::sleep(Duration::from_millis(12 - seed));
                format!("{group}{seed}")
            });
            assert_eq!(results, expected, "{threads} threads");
        }
    }

    #[test]
    fn no_group_and_no_seed_give_no_result() {
        let none: [((), u64); 0] = [];
        assert!(per_seed(3, 0, &none, |_, seed| seed).is_empty());
        let empty = per_seed(3, 0, &[((), 0)], |_, seed| seed);
        assert_eq!(empty, vec![Vec::<u64>::new()]);
    }

    #[test]
    fn the_seeds_go_on_from_zero_behind_the_largest_one() {
        let seeds = per_seed(2, u64::MAX, &[((), 3)], |_, seed| seed);
        assert_eq!(seeds, [[u64::MAX, 0, 1]]);
    }
}
