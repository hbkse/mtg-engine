//! Every choice of targets for a spell, an ability or the pending decision
//! (rule 601.2c), from `queries::target_options`, slot by slot, encoded as
//! an action carries them: each slot's targets in order, `Unchosen` for an optional
//! slot left empty, a divided slot (601.2d) naming a target once per unit.

use mtg_engine_core::queries::{TargetOptions, TargetQuery, target_options};
use mtg_engine_core::target::Target;
use mtg_engine_core::{GameState, PlayerId};

use crate::gaps::{Gaps, compositions, each_subset};

/// At most this many target vectors for one action.
pub const MAX_TARGET_VECTORS: usize = 20_000;

/// The fewest and most targets a slot takes.
fn range(o: &TargetOptions, x: Option<u32>) -> (usize, usize) {
    let n = o
        .max_count
        .or(if o.count_x { x } else { None })
        .map(|n| n as usize);
    let none = o.optional || o.any_number;
    if let Some(n) = n {
        let min = if o.exact {
            n
        } else if none {
            0
        } else {
            n.min(1)
        };
        return (min, n);
    }
    if o.any_number || divide_total(o, x).is_some() {
        return (if none { 0 } else { 1 }, o.legal.len());
    }
    (if none { 0 } else { 1 }, 1)
}

fn divide_total(o: &TargetOptions, x: Option<u32>) -> Option<u32> {
    o.divide_total.or(if o.divide_x { x } else { None })
}

/// Every target vector for `query` (with `x` announced, if any), or `None`
/// when the query is refused (no such spell or ability that way).
pub fn target_vectors(
    s: &GameState,
    player: PlayerId,
    query: &TargetQuery,
    x: Option<u32>,
    gaps: &mut Gaps,
) -> Option<Vec<Vec<Target>>> {
    let mut q = query.clone();
    q.x = x.or(q.x);
    let opts = target_options(s, player, &q).ok()?;
    let mut out = vec![];
    let mut capped = false;
    // Rule 601.2d: a total that depends on what pays the cost, with each.
    let paid_with: Vec<_> = opts
        .iter()
        .flat_map(|o| o.divide_paid_with.clone())
        .collect();
    if paid_with.is_empty() {
        go(s, player, &q, x, 0, vec![], opts, &mut out, &mut capped);
    }
    for id in paid_with {
        q.paid_with = vec![id];
        let opts = target_options(s, player, &q).ok()?;
        go(s, player, &q, x, 0, vec![], opts, &mut out, &mut capped);
    }
    out.dedup();
    if capped {
        gaps.add("over 20000 target choices for one action (first 20000)");
    }
    Some(out)
}

#[allow(clippy::too_many_arguments)]
fn go(
    s: &GameState,
    player: PlayerId,
    q: &TargetQuery,
    x: Option<u32>,
    slot: usize,
    chosen: Vec<Target>,
    opts: Vec<TargetOptions>,
    out: &mut Vec<Vec<Target>>,
    capped: &mut bool,
) {
    if out.len() >= MAX_TARGET_VECTORS {
        *capped = true;
        return;
    }
    if slot >= opts.len() {
        out.push(chosen);
        return;
    }
    let o = &opts[slot];
    let (min, max) = range(o, x);
    let total = divide_total(o, x);
    let later_depends = opts[slot + 1..].iter().any(|o| o.depends_on_earlier);
    let mut take = |list: Vec<Target>| {
        let add = if list.is_empty() && o.optional && !o.any_number {
            vec![Target::Unchosen]
        } else {
            list
        };
        let mut next = chosen.clone();
        next.extend(add);
        let next_opts = if later_depends {
            let mut q2 = q.clone();
            q2.chosen = next.clone();
            match target_options(s, player, &q2) {
                Ok(o) => o,
                Err(_) => return true,
            }
        } else {
            opts.clone()
        };
        go(s, player, q, x, slot + 1, next, next_opts, out, capped);
        !*capped
    };
    // One set at a time: on a crowded board there may be far more than fit
    // in memory.
    each_subset(o.legal.len(), min, max, &mut |set| {
        let picked: Vec<Target> = set.iter().map(|&i| o.legal[i]).collect();
        match total {
            Some(total) if !picked.is_empty() => {
                // "Up to that many": any smaller total too.
                let least = if o.divide_up_to { 1 } else { total };
                (least..=total)
                    .flat_map(|n| compositions(n, picked.len()))
                    .all(|parts| {
                        let mut list = vec![];
                        for (t, n) in picked.iter().zip(&parts) {
                            for _ in 0..*n {
                                list.push(*t);
                            }
                        }
                        take(list)
                    })
            }
            _ => take(picked),
        }
    });
}
