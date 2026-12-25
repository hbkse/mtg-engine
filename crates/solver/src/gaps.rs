//! What the move generator couldn't enumerate. A search that recorded any
//! gap is not a proof: some legal line may have been left out.

use std::collections::BTreeMap;

/// Each reason a choice wasn't fully enumerated, with how many times it
/// came up.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Gaps(pub BTreeMap<String, u64>);

impl Gaps {
    pub fn add(&mut self, why: impl Into<String>) {
        *self.0.entry(why.into()).or_insert(0) += 1;
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn merge(&mut self, other: &Gaps) {
        for (k, v) in &other.0 {
            *self.0.entry(k.clone()).or_insert(0) += v;
        }
    }
}

/// Every subset of `0..n` with between `min` and `max` elements, in
/// increasing size, each in increasing order.
pub fn subsets(n: usize, min: usize, max: usize) -> Vec<Vec<usize>> {
    subsets_capped(n, min, max, usize::MAX)
}

/// `subsets`, at most `cap` of them (the first ones).
pub fn subsets_capped(n: usize, min: usize, max: usize, cap: usize) -> Vec<Vec<usize>> {
    let mut out = vec![];
    if cap > 0 {
        each_subset(n, min, max, &mut |set| {
            out.push(set.to_vec());
            out.len() < cap
        });
    }
    out
}

/// Calls `each` with the same subsets in the same order, none made ahead of
/// need, until it says to stop: there may be far more than fit in memory.
pub fn each_subset(n: usize, min: usize, max: usize, each: &mut dyn FnMut(&[usize]) -> bool) {
    for k in min..=max.min(n) {
        let mut cur: Vec<usize> = (0..k).collect();
        loop {
            if !each(&cur) {
                return;
            }
            // The last that can move up does, and those after it follow.
            let Some(i) = (0..k).rev().find(|&i| cur[i] < n - k + i) else {
                break;
            };
            cur[i] += 1;
            for j in i + 1..k {
                cur[j] = cur[j - 1] + 1;
            }
        }
    }
}

/// Every ordering of `items`.
pub fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = vec![];
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, first.clone());
            out.push(p);
        }
    }
    out
}

/// The first `cap` orderings of `items`, in `permutations`' order, made
/// without making the rest.
pub fn permutations_capped<T: Clone>(items: &[T], cap: usize) -> Vec<Vec<T>> {
    fn go<T: Clone>(rest: &mut Vec<T>, cur: &mut Vec<T>, out: &mut Vec<Vec<T>>, cap: usize) {
        if out.len() >= cap {
            return;
        }
        if rest.is_empty() {
            out.push(cur.clone());
            return;
        }
        for i in 0..rest.len() {
            let x = rest.remove(i);
            cur.push(x);
            go(rest, cur, out, cap);
            let x = cur.pop().expect("pushed above");
            rest.insert(i, x);
            if out.len() >= cap {
                return;
            }
        }
    }
    let mut out = vec![];
    go(&mut items.to_vec(), &mut vec![], &mut out, cap);
    out
}

/// How many orderings `n` items have (saturating).
pub fn factorial(n: usize) -> usize {
    (1..=n).fold(1usize, |a, b| a.saturating_mul(b))
}

/// The cartesian product of `lists`, in `product`'s order, made one
/// element at a time.
pub fn product_iter<T: Clone>(lists: &[Vec<T>]) -> impl Iterator<Item = Vec<T>> + '_ {
    let mut index = vec![0usize; lists.len()];
    let mut done = lists.iter().any(|l| l.is_empty());
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        let item: Vec<T> = lists
            .iter()
            .zip(&index)
            .map(|(l, &i)| l[i].clone())
            .collect();
        // The last list varies fastest, as in `product`.
        done = true;
        for k in (0..lists.len()).rev() {
            index[k] += 1;
            if index[k] < lists[k].len() {
                done = false;
                break;
            }
            index[k] = 0;
        }
        Some(item)
    })
}

/// Every way to write `total` as `parts` positive integers, in order.
pub fn compositions(total: u32, parts: usize) -> Vec<Vec<u32>> {
    if parts == 0 {
        return if total == 0 { vec![vec![]] } else { vec![] };
    }
    if parts == 1 {
        return if total >= 1 {
            vec![vec![total]]
        } else {
            vec![]
        };
    }
    let mut out = vec![];
    for first in 1..=total.saturating_sub(parts as u32 - 1) {
        for mut rest in compositions(total - first, parts - 1) {
            rest.insert(0, first);
            out.push(rest);
        }
    }
    out
}

/// Every multiset of `k` items from `0..n`, as non-decreasing sequences.
pub fn multisets(n: usize, k: usize) -> Vec<Vec<usize>> {
    let mut out = vec![];
    fn go(n: usize, k: usize, from: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if cur.len() == k {
            out.push(cur.clone());
            return;
        }
        for i in from..n {
            cur.push(i);
            go(n, k, i, cur, out);
            cur.pop();
        }
    }
    go(n, k, 0, &mut vec![], &mut out);
    out
}

/// The cartesian product of `lists`.
pub fn product<T: Clone>(lists: &[Vec<T>]) -> Vec<Vec<T>> {
    let mut out: Vec<Vec<T>> = vec![vec![]];
    for list in lists {
        let mut next = Vec::with_capacity(out.len() * list.len());
        for prefix in &out {
            for item in list {
                let mut p = prefix.clone();
                p.push(item.clone());
                next.push(p);
            }
        }
        out = next;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subsets_by_size_then_in_order() {
        for (n, min, max) in [
            (5, 0, 5),
            (6, 2, 4),
            (4, 3, 9),
            (3, 0, 0),
            (2, 3, 4),
            (0, 0, 2),
        ] {
            let mut all: Vec<Vec<usize>> = (0..1usize << n)
                .map(|bits| (0..n).filter(|i| bits >> i & 1 == 1).collect())
                .filter(|set: &Vec<usize>| (min..=max).contains(&set.len()))
                .collect();
            all.sort_by_key(|set| (set.len(), set.clone()));
            assert_eq!(subsets(n, min, max), all, "{n} {min} {max}");
            all.truncate(3);
            assert_eq!(subsets_capped(n, min, max, 3), all, "{n} {min} {max}");
        }
    }
}
