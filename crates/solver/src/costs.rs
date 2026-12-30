//! Every answer to a cost's choices (`queries::CostChoice`, rules 118.3,
//! 601.2b, 602.2b): the `Payment.additional` entries each way of paying it
//! names. `apply` judges each one; this only lists them.

use mtg_engine_core::action::AdditionalCost;
use mtg_engine_core::queries::{CostChoice, CostChoiceKind};
use mtg_engine_core::{CounterKind, ObjectId};

use crate::gaps::{Gaps, product, subsets, subsets_capped};

/// At most this many answers to one cost choice.
const MAX_ANSWERS: usize = 4096;

/// Every way to answer `c` (with X announced as `x`), each the entries it
/// adds to `Payment.additional` (empty: nothing named, where that's an
/// answer).
pub fn answers(c: &CostChoice, x: u32, gaps: &mut Gaps) -> Vec<Vec<AdditionalCost>> {
    use AdditionalCost as A;
    use CostChoiceKind as K;
    let cands = &c.candidates;
    let n = cands.len();
    let each =
        |f: &dyn Fn(ObjectId) -> A| -> Vec<Vec<A>> { cands.iter().map(|&o| vec![f(o)]).collect() };
    let sets = |min: usize, max: usize| -> Vec<Vec<ObjectId>> {
        subsets_capped(n, min, max, MAX_ANSWERS)
            .into_iter()
            .map(|s| s.into_iter().map(|i| cands[i]).collect())
            .collect()
    };
    let one_each = |min: usize, max: usize, f: &dyn Fn(ObjectId) -> A| -> Vec<Vec<A>> {
        sets(min, max)
            .into_iter()
            .map(|s| s.into_iter().map(f).collect())
            .collect()
    };
    let none = || vec![vec![]];
    // Subsets whose values add up to at least `need` (crew, collect
    // evidence): every subset, at most 2^16 of them looked at.
    let all_capped = n > 16;
    let sum_at_least = |need: i64| -> Vec<Vec<ObjectId>> {
        subsets_capped(n, 1, n, 1 << 16)
            .into_iter()
            .filter(|s| {
                s.iter()
                    .map(|&i| c.values.get(i).copied().unwrap_or(0) as i64)
                    .sum::<i64>()
                    >= need
            })
            .take(MAX_ANSWERS)
            .map(|s| s.into_iter().map(|i| cands[i]).collect())
            .collect()
    };
    if all_capped
        && matches!(
            c.kind,
            CostChoiceKind::Crew | CostChoiceKind::CollectEvidence
        )
    {
        gaps.add(format!(
            "cost choice {:?} with over 16 candidates (first subsets)",
            c.kind
        ));
    }
    let count = c.count;
    let x = x as usize;
    let out: Vec<Vec<A>> = match c.kind {
        K::Sacrifice => one_each(count.max(1), count.max(1), &A::Sacrifice),
        K::Discard => one_each(count.max(1), count.max(1), &A::Discard),
        K::Tap => sets(count, count)
            .into_iter()
            .map(|s| vec![A::Tap(s)])
            .collect(),
        K::TapX => sets(x, x).into_iter().map(|s| vec![A::Tap(s)]).collect(),
        K::DiscardX => one_each(x, x, &A::Discard),
        K::SacrificeX => one_each(x, x, &A::Sacrifice),
        K::ExileX => one_each(x, x, &A::Exile),
        K::ReturnX => one_each(x, x, &A::Return),
        K::TapAny | K::TapForMana => {
            let mut v: Vec<Vec<A>> = none();
            v.extend(sets(1, n).into_iter().map(|s| vec![A::Tap(s)]));
            v
        }
        K::TapOrPay => {
            let mut v = none();
            v.extend(cands.iter().map(|&o| vec![A::Tap(vec![o])]));
            v
        }
        K::Crew => sum_at_least(c.power.unwrap_or(0) as i64)
            .into_iter()
            .map(|s| vec![A::Tap(s)])
            .collect(),
        K::SacrificeOrPay => [none(), each(&A::Sacrifice)].concat(),
        K::BeholdOrPay => [none(), each(&A::Behold)].concat(),
        K::Exile => one_each(count.max(1), count.max(1), &A::Exile),
        K::Reveal => one_each(count.max(1), count.max(1), &A::Reveal),
        K::Convoke => {
            let mut v = none();
            v.extend(sets(1, n).into_iter().map(|s| vec![A::Convoke(s)]));
            v
        }
        K::Delve => {
            let mut v = none();
            v.extend(sets(1, n).into_iter().map(|s| vec![A::Delve(s)]));
            v
        }
        K::Improvise => {
            let mut v = none();
            v.extend(sets(1, n).into_iter().map(|s| vec![A::Improvise(s)]));
            v
        }
        K::Waterbend => {
            let max = if count == 0 { n } else { count };
            let mut v = none();
            v.extend(sets(1, max).into_iter().map(|s| vec![A::Waterbend(s)]));
            v
        }
        K::ExileOrPay => {
            let mut v = none();
            v.extend(one_each(count, count, &A::Exile));
            v
        }
        K::RemoveCounters => counters_removed(c, count as u32)
            .into_iter()
            .map(|r| vec![A::RemoveCountersOfKind(r)])
            .collect(),
        K::RemoveCountersX => counters_removed(c, x as u32)
            .into_iter()
            .map(|r| vec![A::RemoveCountersOfKind(r)])
            .collect(),
        K::Casualty => {
            let mut v = none();
            v.extend(one_each(1, count.max(1), &A::Casualty));
            v
        }
        K::Teamwork => {
            let mut v = none();
            v.extend(sets(1, n).into_iter().map(|s| vec![A::Teamwork(s)]));
            v
        }
        K::DiscardOrPay => [none(), each(&A::Discard)].concat(),
        K::DiscardOrLife => [vec![vec![A::PayLife]], each(&A::Discard)].concat(),
        K::SacrificeOrDiscard => cands
            .iter()
            .map(|&o| {
                if c.discard.contains(&o) {
                    vec![A::Discard(o)]
                } else {
                    vec![A::Sacrifice(o)]
                }
            })
            .collect(),
        K::Conspire => {
            let mut v = none();
            v.extend(
                sets(count.max(2), count.max(2))
                    .into_iter()
                    .map(|s| vec![A::Conspire(s)]),
            );
            v
        }
        K::Behold => one_each(count.max(1), count.max(1), &A::Behold),
        K::Blight => each(&A::Blight),
        K::BlightOrPay => [none(), each(&A::Blight)].concat(),
        K::Return => one_each(count.max(1), count.max(1), &A::Return),
        K::Unattach => each(&A::Unattach),
        K::PutIntoGraveyard => one_each(count.max(1), count.max(1), &A::PutIntoGraveyard),
        K::Choose => each(&A::Choose),
        K::CreatureType => {
            if c.by_creature_type.is_empty() {
                gaps.add(
                    "cost choosing a creature type with nothing to behold (names not enumerated)",
                );
            }
            c.by_creature_type
                .keys()
                .map(|t| vec![A::CreatureType(t.clone())])
                .collect()
        }
        K::ExileAny => one_each(count, c.max.unwrap_or(n), &A::Exile),
        K::Harmonize => [none(), each(&A::Harmonize)].concat(),
        K::Emerge => each(&A::Emerge),
        K::Offering => [none(), each(&A::Offering)].concat(),
        K::SacrificeAny => one_each(count, c.max.unwrap_or(n), &A::Sacrifice),
        K::Forage => {
            let exile_from: Vec<ObjectId> = c.exile.clone();
            let mut v: Vec<Vec<A>> = vec![];
            if c.mana.is_some() {
                v.push(vec![]);
            }
            for s in subsets(exile_from.len(), count.max(3), count.max(3)) {
                v.push(s.into_iter().map(|i| A::Exile(exile_from[i])).collect());
            }
            for &o in cands.iter().filter(|o| !exile_from.contains(o)) {
                v.push(vec![A::Sacrifice(o)]);
            }
            v
        }
        K::CollectEvidence => sum_at_least(c.mana_value.unwrap_or(0) as i64)
            .into_iter()
            .map(|s| vec![A::CollectEvidence(s)])
            .collect(),
        K::OneOf => {
            let mut v = vec![];
            for (i, opt) in c.options.iter().enumerate() {
                let inner: Vec<Vec<Vec<A>>> = opt
                    .choices
                    .iter()
                    .map(|ch| answers(ch, x as u32, gaps))
                    .collect();
                for combo in product(&inner) {
                    let mut entries = vec![A::OneOf(i)];
                    entries.extend(combo.into_iter().flatten());
                    v.push(entries);
                }
            }
            v
        }
        K::Untap => sets(count, count)
            .into_iter()
            .map(|s| vec![A::Untap(s)])
            .collect(),
    };
    if out.len() >= MAX_ANSWERS {
        gaps.add(format!(
            "cost choice {:?}: over {MAX_ANSWERS} answers (first ones)",
            c.kind
        ));
    }
    out
}

/// Every way to name `total` counters for `c`: from among all it lists, or
/// from one object.
fn counters_removed(c: &CostChoice, total: u32) -> Vec<Vec<(ObjectId, CounterKind, u32)>> {
    if !c.one_object || total == 0 {
        return removals(&c.counters, total);
    }
    c.counters
        .chunk_by(|a, b| a.0 == b.0)
        .flat_map(|its| removals(its, total))
        .collect()
}

/// Every way to remove `total` counters from among `counters` (object,
/// kind, how many it has).
fn removals(
    counters: &[(ObjectId, CounterKind, u32)],
    total: u32,
) -> Vec<Vec<(ObjectId, CounterKind, u32)>> {
    let mut out = vec![];
    fn go(
        counters: &[(ObjectId, CounterKind, u32)],
        i: usize,
        left: u32,
        cur: &mut Vec<(ObjectId, CounterKind, u32)>,
        out: &mut Vec<Vec<(ObjectId, CounterKind, u32)>>,
    ) {
        if out.len() >= MAX_ANSWERS {
            return;
        }
        if left == 0 {
            out.push(cur.clone());
            return;
        }
        if i >= counters.len() {
            return;
        }
        let (o, k, has) = &counters[i];
        for n in (0..=(*has).min(left)).rev() {
            if n > 0 {
                cur.push((*o, k.clone(), n));
            }
            go(counters, i + 1, left - n, cur, out);
            if n > 0 {
                cur.pop();
            }
        }
    }
    go(counters, 0, total, &mut vec![], &mut out);
    out
}
