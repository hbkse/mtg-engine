//! Every distinct way to pay an action's mana (rules 601.2g-h, 602.2b),
//! up to equivalence: which mana sources are activated (and the mana each
//! chosen to add), how many Phyrexian symbols are paid with life, and,
//! with mana floating, which of it is spent. Each candidate is tried with
//! `apply`; the ones it accepts are the payments.
//!
//! Equivalences (each one keeps a single representative):
//!
//! - **Interchangeable sources.** Two sources whose permanents are equal in
//!   everything but identity (id, timestamps), are not creatures, have the
//!   same characteristics and the same continuous effects on them, have
//!   nothing attached, and offer the same mana ability: which of them is
//!   tapped can't matter (except through the battlefield order, which the
//!   rules and the blocking policy only read for creatures and attackers),
//!   so only the first ones of each class in battlefield order are used,
//!   with their mana choices in one order.
//! - **Minimal source sets.** A payment is listed only if no source in it
//!   can be left out (with the others' choices kept) and the action still
//!   be paid. Tapping an extra source as part of the payment only adds its
//!   mana to the pool, which is the same as activating that mana ability on
//!   its own first (a move the search makes, `moves::floats`); the pool's
//!   choice then covers what the extra mana would have paid.
//!   Mana abilities whose own cost names objects are left to that move too:
//!   using one here matters when it takes a target of the spell, or pays for
//!   something as it resolves, and that is reported as a gap.
//! - **Which mana pays** (rule 106.4). With two or more kinds of mana in
//!   the pool to choose from (floating, or left over by the sources
//!   tapped), each distinct choice of the units that pay
//!   (`Payment::pool`, units equal in content being interchangeable) is
//!   tried, besides the engine's own (`pool: None`); the units the sources
//!   add are found by activating them in order on a copy of the state.

use mtg_engine_core::action::{AdditionalCost, ManaSource, Payment};
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::life_choices;
use mtg_engine_core::queries::{
    ManaSourceOption, ManaWay, life_payable_symbols, mana_sources, paying_life_for,
    with_triggered_mana,
};
use mtg_engine_core::{GameAction, GameState, ManaType, ObjectId, PlayerId};

use crate::play::apply;

use crate::gaps::{Gaps, multisets};
use crate::play::flags;

/// At most this many candidate payments tried for one action.
const MAX_TRIED: usize = 3000;

/// One way to activate a source while paying: the mana it adds when it
/// chooses, and the entries it names in `Payment.additional`.
#[derive(Clone, Debug)]
struct Variant {
    mana_choice: Option<ManaType>,
    extra: Vec<AdditionalCost>,
}

/// The payment of an action, if it has one.
pub fn payment_mut(a: &mut GameAction) -> Option<&mut Payment> {
    match a {
        GameAction::CastSpell { payment, .. }
        | GameAction::ActivateAbility { payment, .. }
        | GameAction::Plot { payment, .. }
        | GameAction::Foretell { payment, .. }
        | GameAction::Suspend { payment, .. }
        | GameAction::TurnFaceUp { payment, .. }
        | GameAction::TakeSpecialAction { payment, .. }
        | GameAction::PutCompanionIntoHand { payment, .. }
        | GameAction::Unlock { payment, .. }
        | GameAction::DeclareAttackers { payment, .. }
        | GameAction::DeclareBlockers { payment, .. } => Some(payment),
        GameAction::PayCost {
            payment: Some(payment),
            ..
        } => Some(payment),
        _ => None,
    }
}

fn variants(
    s: &GameState,
    player: PlayerId,
    src: &ManaSourceOption,
    gaps: &mut Gaps,
) -> Vec<Variant> {
    own_variants(src, gaps)
        .into_iter()
        .flat_map(|v| {
            let combination = v
                .extra
                .iter()
                .find_map(|c| match c {
                    AdditionalCost::ManaCombination { mana, .. } => Some(mana.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            let way = ManaWay {
                mana_choice: v.mana_choice,
                named: v.extra,
            };
            // Rule 605.3b: with each color its triggered mana abilities offer.
            with_triggered_mana(s, player, src, &combination, way)
        })
        .map(|way| Variant {
            mana_choice: way.mana_choice,
            extra: way.named,
        })
        .collect()
}

/// The ways to choose `src`'s own mana.
fn own_variants(src: &ManaSourceOption, gaps: &mut Gaps) -> Vec<Variant> {
    if !src.players.is_empty() {
        gaps.add("mana ability that may add its mana for another player (activator only)");
    }
    let mut extra = vec![];
    if !src.choices.is_empty() {
        if src.choices.len() > src.choice_count as usize {
            gaps.add("mana ability choosing among objects (the engine's choice)");
        }
        extra.push(AdditionalCost::ManaAbilityChoice {
            source: src.object,
            ability: src.ability,
            objects: src
                .choices
                .iter()
                .copied()
                .take(src.choice_count as usize)
                .collect(),
        });
    }
    if src.combination > 0 {
        // Rule 106.1a: each way its colors may differ, or any colors.
        let ways: Vec<Vec<ManaType>> = match src.combination_counts.is_empty() {
            false => src.different_colors(),
            true => multisets(src.options.len(), src.combination as usize)
                .into_iter()
                .map(|m| m.into_iter().map(|i| src.options[i]).collect())
                .collect(),
        };
        return ways
            .into_iter()
            .map(|mana| {
                let mut e = extra.clone();
                e.push(AdditionalCost::ManaCombination {
                    source: src.object,
                    ability: src.ability,
                    mana,
                });
                Variant {
                    mana_choice: None,
                    extra: e,
                }
            })
            .collect();
    }
    if !src.options.is_empty() {
        return src
            .options
            .iter()
            .map(|m| Variant {
                mana_choice: Some(*m),
                extra: extra.clone(),
            })
            .collect();
    }
    vec![Variant {
        mana_choice: None,
        extra,
    }]
}

/// Whether paying with `a` or `b` can't make a difference (see the module
/// documentation).
fn interchangeable(s: &GameState, a: &ManaSourceOption, b: &ManaSourceOption) -> bool {
    if a.ability != b.ability
        || a.options != b.options
        || a.produces != b.produces
        || a.combination != b.combination
        || !a.choices.is_empty()
        || !b.choices.is_empty()
        || !a.players.is_empty()
        || !b.players.is_empty()
    {
        return false;
    }
    let (Some(x), Some(y)) = (s.object(a.object), s.object(b.object)) else {
        return false;
    };
    if x.zone != y.zone {
        return false;
    }
    let anon = |o: &mtg_engine_core::GameObject| {
        let mut o = o.clone();
        o.id = ObjectId(0);
        o.previous_id = None;
        o.timestamp = 0;
        o.counter_timestamps.clear();
        o
    };
    let (Some(cx), Some(cy)) = (
        s.characteristics_arc(a.object),
        s.characteristics_arc(b.object),
    ) else {
        return false;
    };
    if cx.types.contains(&CardType::Creature) || cy.types.contains(&CardType::Creature) {
        return false;
    }
    let attached = |id: ObjectId| {
        s.objects.values().any(|o| {
            o.attached_to == Some(id)
                || o.linked_objects.contains(&id)
                || o.exiled_with.contains(&id)
        })
    };
    cx == cy
        && anon(x) == anon(y)
        && !attached(a.object)
        && !attached(b.object)
        && s.continuous_effects
            .iter()
            .all(|e| e.affected.contains(&a.object) == e.affected.contains(&b.object))
}

/// The classes of `sources` (each source's class is the first source it's
/// interchangeable with).
fn classes(s: &GameState, sources: &[ManaSourceOption]) -> Vec<usize> {
    (0..sources.len())
        .map(|i| {
            (0..i)
                .find(|&j| interchangeable(s, &sources[i], &sources[j]))
                .unwrap_or(i)
        })
        .collect()
}

/// A player's mana sources in a state, sorted into classes of
/// interchangeable ones, with each one's ways to be activated.
pub struct Sources {
    pub sources: Vec<ManaSourceOption>,
    /// Per class: its first source, and its members in order.
    pub class_members: Vec<(usize, Vec<usize>)>,
    vars: Vec<Vec<Variant>>,
    /// The mana each source adds when activated on its own now, measured
    /// (triggered mana abilities included); `None` if not known.
    amounts: Vec<Option<usize>>,
}

impl Sources {
    pub fn of(s: &GameState, player: mtg_engine_core::PlayerId, gaps: &mut Gaps) -> Sources {
        s.with_layers(|| {
            let sources = mana_sources(s, player);
            let class = classes(s, &sources);
            let vars: Vec<Vec<Variant>> = sources
                .iter()
                .map(|m| variants(s, player, m, gaps))
                .collect();
            let mut class_members: Vec<(usize, Vec<usize>)> = vec![];
            for (i, &c) in class.iter().enumerate() {
                match class_members.iter_mut().find(|(k, _)| *k == c) {
                    Some((_, m)) => m.push(i),
                    None => class_members.push((c, vec![i])),
                }
            }
            // Measured once per class (its members are interchangeable).
            let mut amounts: Vec<Option<usize>> = vec![None; sources.len()];
            let pool = s.player(player).mana_pool.total() as usize;
            for (first, members) in &class_members {
                let src = &sources[*first];
                let Some(v) = vars[*first].first() else {
                    continue;
                };
                let a = GameAction::activate(player, src.object, src.ability)
                    .mana_choice(v.mana_choice)
                    .payment(Payment {
                        additional: v.extra.clone(),
                        ..Payment::default()
                    })
                    .build();
                let measured = apply(s, a, &flags())
                    .ok()
                    .filter(|after| after.pending.is_none())
                    .map(|after| {
                        (after.player(player).mana_pool.total() as usize).saturating_sub(pool)
                    });
                // A source whose activation alone can't be measured (it has
                // other costs to pay) is unknown.
                for &m in members {
                    amounts[m] = measured.filter(|n| *n > 0);
                }
            }
            Sources {
                sources,
                class_members,
                vars,
                amounts,
            }
        })
    }

    /// Each way to activate source `i`: the mana it adds when it chooses,
    /// and the entries it names in `Payment.additional`.
    pub fn variants_of(&self, i: usize) -> Vec<(Option<ManaType>, Vec<AdditionalCost>)> {
        self.vars[i]
            .iter()
            .map(|v| (v.mana_choice, v.extra.clone()))
            .collect()
    }
}

/// Every distinct payment for `action` (whose other choices are set): the
/// actions `apply` accepts, with the states it returns. The symbols of its
/// cost that may be paid with 2 life (rule 107.4f) are paid so in every way.
/// `srcs`: the acting player's sources in `s`.
pub fn payments(
    s: &GameState,
    srcs: &Sources,
    action: &GameAction,
    gaps: &mut Gaps,
) -> Vec<(GameAction, GameState)> {
    let _t = crate::prof::time(9);
    let player = action.player();
    let sources = &srcs.sources;
    // A mana ability whose own cost names objects ("Sacrifice a creature: Add
    // ...", `ManaSource::costs`) is only activated beforehand
    // (`moves::floats`), never tried here.
    let class_members: &Vec<(usize, Vec<usize>)> = &srcs
        .class_members
        .iter()
        .filter(|(first, _)| !sources[*first].names_objects())
        .cloned()
        .collect();
    let left_out = class_members.len() < srcs.class_members.len();
    let vars = &srcs.vars;
    let pool_total = s.player(player).mana_pool.total() as usize;
    // The mana each source adds (None: not known in advance).
    let amount = |i: usize| -> Option<usize> { srcs.amounts[i] };
    let payable = life_payable_symbols(s, action);
    let lifes = life_choices(&payable);
    let mut out: Vec<(GameAction, GameState)> = vec![];
    // With no mana and nothing to make any, what's payable needs none.
    if sources.is_empty() && pool_total == 0 {
        for life in &lifes {
            let mut a = paying_life_for(action, life, &payable);
            let p = payment_mut(&mut a).expect("an action with a payment");
            p.mana_sources.clear();
            if let Ok(after) = apply(s, a.clone(), &flags()) {
                out.push((a, after));
            }
        }
        return out;
    }
    let mut needs: Vec<Option<usize>> = vec![];
    let mut tried = 0;
    for life in &lifes {
        let a0 = paying_life_for(action, life, &payable);
        // The mana the costs need, found by paying from a pool holding plenty
        // of every type. A refusal there for any reason but the payment
        // means no payment makes the action legal.
        let needed = {
            let _t = crate::prof::time(14);
            mana_needed(s, &a0)
        };
        let needed = match needed {
            Ok(n) => Some(n),
            Err(Probe::Unpaid) => None,
            Err(Probe::Illegal) => {
                needs.push(Some(usize::MAX));
                continue;
            }
        };
        needs.push(needed);
        if left_out && needed != Some(0) {
            gaps.add("mana ability whose cost names objects, while paying (beforehand only)");
        }
        // A minimal payment taps at most as many sources as the mana the
        // cost needs (each source pays at least one of it, or it could be
        // left out).
        let most = needed.map_or(sources.len(), |n| n.min(sources.len()));
        if std::env::var("SOLVER_DEBUG_PAY").is_ok() {
            eprintln!(
                "debug pay: pool {pool_total} needed {needed:?}, most {most}, sources {:?}, classes {:?}",
                sources
                    .iter()
                    .map(|m| (m.object.0, m.produces.clone(), m.options.clone()))
                    .collect::<Vec<_>>(),
                class_members
            );
        }
        let mut found: Vec<Vec<Vec<usize>>> = vec![];
        let mut stop = false;
        for size in 0..=most {
            let mut picks: Vec<Vec<usize>> = vec![];
            enumerate(
                class_members,
                vars,
                0,
                size,
                &mut picks,
                &mut |combo: &[Vec<usize>]| {
                    if stop {
                        return;
                    }
                    // Not enough mana in all: can't pay.
                    if let Some(n) = needed {
                        let mut total = Some(pool_total);
                        for (j, pick) in combo.iter().enumerate() {
                            let members = &class_members[j].1;
                            for &m in members.iter().take(pick.len()) {
                                total = match (total, amount(m)) {
                                    (Some(t), Some(a)) => Some(t + a),
                                    _ => None,
                                };
                            }
                        }
                        if total.is_some_and(|t| t < n) {
                            return;
                        }
                    }
                    let cc: Vec<Vec<usize>> = combo
                        .iter()
                        .enumerate()
                        .map(|(j, p)| {
                            let mut v = vec![0; vars[class_members[j].0].len()];
                            for &i in p {
                                v[i] += 1;
                            }
                            v
                        })
                        .collect();
                    if found.iter().any(|f| {
                        f.iter()
                            .zip(&cc)
                            .all(|(fv, cv)| fv.iter().zip(cv).all(|(a, b)| a <= b))
                    }) {
                        return;
                    }
                    tried += 1;
                    if tried > MAX_TRIED {
                        stop = true;
                        return;
                    }
                    let mut a = a0.clone();
                    let p = payment_mut(&mut a).expect("an action with a payment");
                    p.mana_sources.clear();
                    for (j, pick) in combo.iter().enumerate() {
                        let members = &class_members[j].1;
                        for (k, &v) in pick.iter().enumerate() {
                            let src = &sources[members[k]];
                            let var = &vars[class_members[j].0][v];
                            p.mana_sources.push(ManaSource::new(
                                src.object,
                                src.ability,
                                var.mana_choice,
                            ));
                            // Each member names its own object in its entries.
                            p.additional
                                .extend(var.extra.iter().map(|e| renamed(e, src.object)));
                        }
                    }
                    match apply(s, a.clone(), &flags()) {
                        Ok(after) => {
                            found.push(cc);
                            // Mana left over: which of the pool's units pay is
                            // the player's choice too (rule 106.4), each
                            // distinct choice by unit content.
                            if let Some(n) = needed {
                                for (b, after_b) in pool_choices(s, &a, n) {
                                    out.push((b, after_b));
                                }
                            }
                            out.push((a, after));
                        }
                        Err(e) => {
                            if std::env::var("SOLVER_DEBUG_PAY").is_ok() {
                                eprintln!(
                                    "debug pay: {:?} -> {e}",
                                    payment_mut(&mut a.clone()).map(|p| p
                                        .mana_sources
                                        .iter()
                                        .map(|m| m.source.0)
                                        .collect::<Vec<_>>())
                                );
                            }
                        }
                    }
                },
            );
            if stop {
                gaps.add(format!(
                    "over {MAX_TRIED} candidate payments for one action"
                ));
                return out;
            }
        }
    }
    // Mana floating: each distinct choice of the units that pay, with no
    // source tapped.
    let pool = &s.player(player).mana_pool;
    if !pool.units.is_empty() {
        let mut kinds: Vec<(usize, Vec<usize>)> = vec![];
        for (i, u) in pool.units.iter().enumerate() {
            match kinds.iter_mut().find(|(k, _)| pool.units[*k] == *u) {
                Some((_, v)) => v.push(i),
                None => kinds.push((i, vec![i])),
            }
        }
        if kinds.len() > 1 {
            let picks: Vec<Vec<usize>> =
                kinds.iter().map(|(_, v)| (0..=v.len()).collect()).collect();
            for counts in crate::gaps::product(&picks) {
                let total: usize = counts.iter().sum();
                let mut units: Vec<usize> = vec![];
                for (j, &c) in counts.iter().enumerate() {
                    units.extend(kinds[j].1.iter().take(c));
                }
                units.sort_unstable();
                for (li, life) in lifes.iter().enumerate() {
                    // Exactly the units that pay the mana cost.
                    let need = needs.get(li).copied().flatten();
                    if total == 0 || (need.is_some() && need != Some(total)) {
                        continue;
                    }
                    let mut a = paying_life_for(action, life, &payable);
                    let p = payment_mut(&mut a).expect("an action with a payment");
                    p.mana_sources.clear();
                    p.pool = Some(units.clone());
                    if let Ok(after) = apply(s, a.clone(), &flags()) {
                        out.push((a, after));
                    }
                }
            }
        }
    }
    out
}

/// `paid` (a payment with mana sources that `apply` accepts) with each
/// other choice of the units that pay its `needed` mana, when its sources
/// leave mana over and the pool then holds units of two or more kinds: the
/// pool the sources make is found by activating them in order on a copy.
fn pool_choices(s: &GameState, paid: &GameAction, needed: usize) -> Vec<(GameAction, GameState)> {
    let mut a = paid.clone();
    let Some(p) = payment_mut(&mut a) else {
        return vec![];
    };
    if p.mana_sources.is_empty() || needed == 0 {
        return vec![];
    }
    let player = paid.player();
    let mut scratch = s.clone();
    for m in &p.mana_sources {
        let extra: Vec<AdditionalCost> = p
            .additional
            .iter()
            .filter(|c| match c {
                AdditionalCost::ManaCombination {
                    source, ability, ..
                }
                | AdditionalCost::ManaAbilityChoice {
                    source, ability, ..
                } => *source == m.source && *ability == m.ability,
                _ => false,
            })
            .cloned()
            .collect();
        let act = GameAction::activate(player, m.source, m.ability)
            .mana_choice(m.mana_choice)
            .payment(Payment {
                additional: extra,
                ..Payment::default()
            })
            .build();
        match apply(&scratch, act, &flags()) {
            Ok(next) if next.pending.is_none() => scratch = next,
            // Can't be reproduced on its own: the engine's choice only.
            _ => return vec![],
        }
    }
    let units = &scratch.player(player).mana_pool.units;
    if units.len() <= needed {
        return vec![];
    }
    let mut kinds: Vec<(usize, Vec<usize>)> = vec![];
    for (i, u) in units.iter().enumerate() {
        match kinds.iter_mut().find(|(k, _)| units[*k] == *u) {
            Some((_, v)) => v.push(i),
            None => kinds.push((i, vec![i])),
        }
    }
    if kinds.len() < 2 {
        return vec![];
    }
    let picks: Vec<Vec<usize>> = kinds.iter().map(|(_, v)| (0..=v.len()).collect()).collect();
    let mut out = vec![];
    for counts in crate::gaps::product(&picks) {
        if counts.iter().sum::<usize>() != needed {
            continue;
        }
        let mut chosen: Vec<usize> = vec![];
        for (j, &c) in counts.iter().enumerate() {
            chosen.extend(kinds[j].1.iter().take(c));
        }
        chosen.sort_unstable();
        let mut b = paid.clone();
        payment_mut(&mut b).expect("a payment").pool = Some(chosen);
        if let Ok(after) = apply(s, b.clone(), &flags()) {
            out.push((b, after));
        }
    }
    out
}

/// Every pick of `size` sources in all, class by class from `j`: for each
/// class, a multiset of its variants (its first members, in order).
fn enumerate(
    classes: &[(usize, Vec<usize>)],
    vars: &[Vec<Variant>],
    j: usize,
    size: usize,
    picks: &mut Vec<Vec<usize>>,
    f: &mut dyn FnMut(&[Vec<usize>]),
) {
    if j == classes.len() {
        if size == 0 {
            f(picks);
        }
        return;
    }
    let (first, members) = &classes[j];
    let rest: usize = classes[j + 1..].iter().map(|(_, m)| m.len()).sum();
    for k in 0..=members.len().min(size) {
        if size - k > rest {
            continue;
        }
        for m in multisets(vars[*first].len(), k) {
            picks.push(m);
            enumerate(classes, vars, j + 1, size - k, picks, f);
            picks.pop();
        }
    }
}

/// `action` tried with a pool holding plenty of every type of mana: the
/// mana it spends, or the engine's refusal.
pub fn probe(s: &GameState, action: &GameAction) -> Result<usize, mtg_engine_core::InvalidAction> {
    let mut rich = s.clone();
    let player = action.player();
    let before: u32 = 40 * ManaType::ALL.len() as u32 + rich.player(player).mana_pool.total();
    for t in ManaType::ALL {
        rich.player_mut(player).mana_pool.add(t, 40);
    }
    let mut a = action.clone();
    if let Some(p) = payment_mut(&mut a) {
        p.mana_sources.clear();
        p.pool = None;
    }
    apply(&rich, a, &crate::play::flags())
        .map(|after| before.saturating_sub(after.player(player).mana_pool.total()) as usize)
}

/// Why the rich-pool probe failed.
enum Probe {
    /// A payment problem: mana restricted to some sources, say; the sources
    /// may still pay.
    Unpaid,
    /// Anything else: no payment makes the action legal.
    Illegal,
}

/// The mana `action`'s costs need: what it spends from a pool holding
/// plenty of every type.
fn mana_needed(s: &GameState, action: &GameAction) -> Result<usize, Probe> {
    match probe(s, action) {
        Ok(n) => Ok(n),
        Err(
            mtg_engine_core::InvalidAction::CannotPayCost { .. }
            | mtg_engine_core::InvalidAction::AlreadyTapped { .. },
        ) => Err(Probe::Unpaid),
        Err(_) => Err(Probe::Illegal),
    }
}

/// A variant's entry with the source it names replaced by `object` (the
/// variants are built for a class's first member).
fn renamed(e: &AdditionalCost, object: ObjectId) -> AdditionalCost {
    match e {
        AdditionalCost::ManaCombination { ability, mana, .. } => AdditionalCost::ManaCombination {
            source: object,
            ability: *ability,
            mana: mana.clone(),
        },
        AdditionalCost::ManaAbilityChoice {
            ability, objects, ..
        } => AdditionalCost::ManaAbilityChoice {
            source: object,
            ability: *ability,
            objects: objects.clone(),
        },
        other => other.clone(),
    }
}
