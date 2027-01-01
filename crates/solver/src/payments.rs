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
//!   nothing attached, and offer the same mana abilities: which of them is
//!   tapped can't matter (except through the battlefield order, which the
//!   rules and the blocking policy only read for creatures and attackers),
//!   so only the first ones of each class in battlefield order are used,
//!   with their mana choices in one order.
//!   One permanent's mana abilities are one member's (`Class`): of two that
//!   tap it only one is used, and another permanent's may be used beside it.
//! - **Equal permanents given up.** Of the ways to pay a cost that only differ
//!   in which of several such permanents they name (sacrifice five Treasures),
//!   one is tried (`one_of_each`).
//! - **Minimal source sets.** A payment is listed only if no source in it
//!   can be left out (with the others' choices kept) and the action still
//!   be paid. Tapping an extra source as part of the payment only adds its
//!   mana to the pool, which is the same as activating that mana ability on
//!   its own first (a move the search makes, `moves::floats`); the pool's
//!   choice then covers what the extra mana would have paid.
//!   Mana abilities whose own cost names objects are left to that move too:
//!   using one here matters when it takes a target of the spell, or pays for
//!   something as it resolves, and that is reported as a gap. So are those
//!   that take mana, when the player has priority: which mana pays for one
//!   is a choice of its own.
//! - **Which mana pays** (rule 106.4). With two or more kinds of mana in
//!   the pool to choose from (floating, or left over by the sources
//!   tapped), each distinct choice of the units that pay
//!   (`Payment::pool`, units equal in content being interchangeable) is
//!   tried, besides the engine's own (`pool: None`); the units the sources
//!   add are found by activating them in order on a copy of the state.
//! - **Which types pay, with none left over.** Where no card reads the types
//!   of mana spent (`canon::Canon::mana_spent_lengths`), the sources tapped
//!   may each add any of their types as long as the cost is paid: with no
//!   mana left over, nothing else of it stays. That holds of ways to use a
//!   permanent that differ in nothing but the type (`Adds::kind`: each is
//!   tried).

use std::collections::HashMap;
use std::ops::RangeInclusive;

use std::cell::OnceCell;

use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::action::{AdditionalCost, ManaSource, Payment};
use mtg_engine_core::card::CardType;
use mtg_engine_core::lookups::Kinds;
use mtg_engine_core::mana::{ManaSymbol, ManaUnit, MaySpend, UnpaidMana, life_choices};
use mtg_engine_core::queries::{
    CastingCost, ManaNeeded, ManaSourceOption, ManaTaken, ManaWay, life_payable_symbols,
    mana_sources, mana_taken, paying_life_for, total_cost, with_triggered_mana,
};
use mtg_engine_core::{GameAction, GameState, InvalidAction, ManaType, ObjectId, PlayerId, Zone};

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

/// Leaves out what makes no difference of the mana in a pool, where no card
/// reads the types and sources of mana spent
/// (`canon::Canon::mana_spent_lengths`): what made it, but for mana with a
/// restriction or something that happens when it's spent, which may look at
/// that; and the order of mana of different types (what pays when the payment
/// doesn't say goes by type, and only of one type by the order).
pub fn forget_sources(units: &mut [ManaUnit]) {
    for unit in units.iter_mut() {
        if unit.restriction.is_none() && unit.rider.is_none() {
            unit.source = None;
        }
    }
    units.sort_by_key(|u| u.kind.index());
}

/// Each one's type, and whether it's from a snow source.
fn types_of(units: &[ManaUnit]) -> Vec<(ManaType, bool)> {
    units.iter().map(|u| (u.kind, u.snow)).collect()
}

/// The units of `pool` in kinds of equal ones: each kind's first, and all of
/// them. `types_read`: whether a card reads the types and sources of mana
/// spent.
fn kinds(pool: &[ManaUnit], types_read: bool) -> Vec<(ManaUnit, Vec<usize>)> {
    let mut kinds: Vec<(ManaUnit, Vec<usize>)> = vec![];
    for (i, u) in pool.iter().enumerate() {
        let mut unit = [u.clone()];
        if !types_read {
            forget_sources(&mut unit);
        }
        let [unit] = unit;
        match kinds.iter_mut().find(|(k, _)| *k == unit) {
            Some((_, v)) => v.push(i),
            None => kinds.push((unit, vec![i])),
        }
    }
    kinds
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

/// Whether paying with `a` or `b`, each the sources of one object, can't
/// make a difference (see the module documentation).
fn interchangeable(s: &GameState, a: &[&ManaSourceOption], b: &[&ManaSourceOption]) -> bool {
    let same = |(a, b): (&&ManaSourceOption, &&ManaSourceOption)| {
        a.ability == b.ability
            && a.options == b.options
            && a.produces == b.produces
            && a.combination == b.combination
            && a.choices.is_empty()
            && b.choices.is_empty()
            && a.players.is_empty()
            && b.players.is_empty()
    };
    if a.len() != b.len() || !a.iter().zip(b).all(same) {
        return false;
    }
    alike(s, a[0].object, b[0].object)
}

/// Whether two permanents are equal in everything but identity and not
/// creatures, so that which of them is used can't matter.
fn alike(s: &GameState, a: ObjectId, b: ObjectId) -> bool {
    let (Some(x), Some(y)) = (s.object(a), s.object(b)) else {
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
    let (Some(cx), Some(cy)) = (s.characteristics_arc(a), s.characteristics_arc(b)) else {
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
        && !attached(a)
        && !attached(b)
        && s.continuous_effects
            .iter()
            .all(|e| e.affected.contains(&a) == e.affected.contains(&b))
}

/// What one cost names, for comparing: which cost it is, and how it uses each permanent.
type Named = (usize, Vec<(u8, ObjectId)>);

/// The ways `combos` to name what an activation of `source` or a spell costs
/// besides mana, one of each that only differ in which of several equal
/// permanents (`alike`) they name: five of nine Treasures are any five. It's
/// the one that names the last of them, as the first ones pay mana. Costs that
/// ask for the same (`asks`, by their places: the first like each) may name
/// theirs in any order ("Sacrifice five Treasures" can be five costs), and no way
/// that gives up or taps one permanent twice is a way to pay. Only for
/// costs that nothing else of the action is chosen before: a target is any of
/// them still, one that's given up or one that's left.
pub fn one_of_each(
    s: &GameState,
    source: Option<ObjectId>,
    asks: &[usize],
    combos: Vec<Vec<Vec<AdditionalCost>>>,
) -> Vec<Vec<Vec<AdditionalCost>>> {
    use AdditionalCost as A;
    if combos.len() < 2 {
        return combos;
    }
    // Each permanent named, with the first one named that's like it.
    let mut first: Vec<(ObjectId, ObjectId)> = vec![];
    let mut class = |id: ObjectId| -> ObjectId {
        if let Some((_, of)) = first.iter().find(|(o, _)| *o == id) {
            return *of;
        }
        let here = |o: ObjectId| {
            Some(o) != source && s.object(o).is_some_and(|o| o.zone == Zone::Battlefield)
        };
        let of = first
            .iter()
            .find(|(o, of)| o == of && here(id) && here(*o) && alike(s, *o, id))
            .map_or(id, |(o, _)| *o);
        first.push((id, of));
        of
    };
    let mut kept: Vec<Vec<Vec<A>>> = vec![];
    let mut at: HashMap<Vec<Named>, usize> = HashMap::new();
    for combo in combos {
        if twice(&combo) {
            continue;
        }
        let mut key = Some(vec![]);
        for (place, answer) in combo.iter().enumerate() {
            let asks = asks.get(place).copied().unwrap_or(place);
            let mut named = Some(vec![]);
            for entry in answer {
                let one = match entry {
                    A::Sacrifice(o) => vec![(0, *o)],
                    A::Return(o) => vec![(1, *o)],
                    A::Exile(o) => vec![(2, *o)],
                    A::Tap(v) => v.iter().map(|o| (3, *o)).collect(),
                    _ => {
                        named = None;
                        break;
                    }
                };
                if let Some(named) = &mut named {
                    named.extend(one.into_iter().map(|(how, o)| (how, class(o))));
                }
            }
            match (&mut key, named) {
                (Some(key), Some(mut named)) => {
                    named.sort_unstable();
                    key.push((asks, named));
                }
                _ => key = None,
            }
        }
        if let Some(key) = &mut key {
            key.sort_unstable();
        }
        if let Some(&i) = key.as_ref().and_then(|k| at.get(k)) {
            kept[i] = combo;
            continue;
        }
        if let Some(k) = key {
            at.insert(k, kept.len());
        }
        kept.push(combo);
    }
    kept
}

/// Whether what's named gives up one object twice, or taps one twice.
fn twice(combo: &[Vec<AdditionalCost>]) -> bool {
    use AdditionalCost as A;
    let (mut gone, mut tapped) = (vec![], vec![]);
    for entry in combo.iter().flatten() {
        match entry {
            A::Sacrifice(o) | A::Return(o) | A::Exile(o) | A::Discard(o) => gone.push(*o),
            A::Tap(v) => tapped.extend(v.iter().copied()),
            _ => {}
        }
    }
    let repeats = |mut named: Vec<ObjectId>| {
        named.sort_unstable();
        named.windows(2).any(|w| w[0] == w[1])
    };
    repeats(gone) || repeats(tapped)
}

/// A player's mana sources in a state, sorted into classes of
/// interchangeable objects, with each one's ways to be activated.
pub struct Sources {
    pub sources: Vec<ManaSourceOption>,
    classes: Vec<Class>,
    vars: Vec<Vec<Variant>>,
    /// The mana each source adds when activated on its own now, measured
    /// (triggered mana abilities included), less what it costs; `None` if
    /// not known.
    amounts: Vec<Option<usize>>,
    /// The mana each source's own cost takes, as its text says.
    takes: Vec<u32>,
    /// By source and variant, `s` after it's activated on its own, once
    /// that's asked (`alone`).
    alone: Vec<Vec<OnceCell<Option<Alone>>>>,
    read: Read,
}

/// The state after a source is activated on its own.
struct Alone {
    after: GameState,
    /// That took no mana.
    free: bool,
}

/// What may be read later of how mana was made and spent.
#[derive(Clone, Copy, Debug)]
pub struct Read {
    /// The types or sources of the mana spent.
    pub types: bool,
    /// The events of this turn of these kinds.
    pub events: Kinds,
}

/// Interchangeable objects that have mana abilities.
struct Class {
    /// Each object's sources, in the order of its abilities.
    members: Vec<Vec<usize>>,
    /// Every way a payment may use one of them.
    uses: Vec<Use>,
    /// By how many sources: the ways to use members for so many in all (a
    /// multiset of `uses`, the members taken in order).
    picks: Vec<OnceCell<Vec<Vec<usize>>>>,
    /// What each of `uses` adds, worked out when needed (`Sources::adds`).
    adds: OnceCell<Vec<Adds>>,
}

/// Some of an object's sources, in the order they're activated: which of
/// them, and the variant of each.
type Use = Vec<(usize, usize)>;

/// The type of each mana a source adds and whether it's from a snow source,
/// and the state after with the types left out.
type Typeless = (Vec<(ManaType, bool)>, GameState);

/// What a use of an object adds to the pool.
struct Adds {
    /// The type of each mana and whether it's from a snow source, when that's
    /// known.
    types: Option<Vec<(ManaType, bool)>>,
    /// The first of the class's uses that differs from it in nothing but the
    /// types.
    kind: usize,
    /// An earlier one differs in nothing at all, as when a land's own ability
    /// is also one its type gives it (rule 305.6).
    again: bool,
}

impl Class {
    /// The most sources a payment may use of its members.
    fn most(&self) -> usize {
        self.uses.iter().map(Vec::len).max().unwrap_or(0) * self.members.len()
    }

    /// The ways to use its members for `size` sources in all (at most
    /// `most`).
    fn picks(&self, size: usize) -> &[Vec<usize>] {
        fn from(
            class: &Class,
            u: usize,
            size: usize,
            now: &mut Vec<usize>,
            out: &mut Vec<Vec<usize>>,
        ) {
            if size == 0 {
                out.push(now.clone());
                return;
            }
            if now.len() == class.members.len() {
                return;
            }
            for (i, used) in class.uses.iter().enumerate().skip(u) {
                if used.len() <= size {
                    now.push(i);
                    from(class, i, size - used.len(), now, out);
                    now.pop();
                }
            }
        }
        self.picks[size].get_or_init(|| {
            let mut out = vec![];
            from(self, 0, size, &mut vec![], &mut out);
            out
        })
    }

    /// Whether leaving some sources out of `more` (a pick) can give `fewer`:
    /// each use in `fewer` is part of one in `more`, each of another.
    fn covers(&self, more: &[usize], fewer: &[usize]) -> bool {
        let Some((first, fewer)) = fewer.split_first() else {
            return true;
        };
        let part = |m: usize| {
            m == *first
                || self.uses[*first]
                    .iter()
                    .all(|one| self.uses[m].contains(one))
        };
        (0..more.len()).any(|i| {
            part(more[i]) && {
                let mut more = more.to_vec();
                more.remove(i);
                self.covers(&more, fewer)
            }
        })
    }
}

/// Every way to use the sources `of` one object for a payment: any of them
/// that aren't two that tap it (rule 602.2b), in any order (one may be to
/// sacrifice it).
fn uses(
    s: &GameState,
    sources: &[ManaSourceOption],
    vars: &[Vec<Variant>],
    of: &[usize],
) -> Vec<Use> {
    let taps = |i: usize| {
        let src = &sources[of[i]];
        let abilities = s.ability_list(src.object);
        matches!(&abilities[src.ability], Ability::Activated(a) if a.costs.contains(&Cost::Tap))
    };
    let taps: Vec<bool> = (0..of.len()).map(taps).collect();
    let mut out: Vec<Use> = vec![];
    let mut last: Vec<Use> = vec![vec![]];
    while !last.is_empty() {
        let mut next = vec![];
        for used in &last {
            for i in 0..of.len() {
                if used.iter().any(|&(u, _)| u == i || (taps[u] && taps[i])) {
                    continue;
                }
                next.extend((0..vars[of[i]].len()).map(|v| {
                    let mut used = used.clone();
                    used.push((i, v));
                    used
                }));
            }
        }
        out.extend(next.iter().cloned());
        last = next;
    }
    out
}

impl Sources {
    /// `player`'s in `s`.
    pub fn of(s: &GameState, player: PlayerId, read: Read, gaps: &mut Gaps) -> Sources {
        s.with_layers(|| {
            let sources = mana_sources(s, player);
            let vars: Vec<Vec<Variant>> = sources
                .iter()
                .map(|m| variants(s, player, m, gaps))
                .collect();
            let mut objects: Vec<Vec<usize>> = vec![];
            for (i, src) in sources.iter().enumerate() {
                match objects.last_mut() {
                    Some(o) if sources[o[0]].object == src.object => o.push(i),
                    _ => objects.push(vec![i]),
                }
            }
            let mut members: Vec<Vec<Vec<usize>>> = vec![];
            for o in objects {
                let of = |o: &[usize]| -> Vec<&ManaSourceOption> {
                    o.iter().map(|&i| &sources[i]).collect()
                };
                let these = of(&o);
                match members
                    .iter_mut()
                    .find(|m| interchangeable(s, &these, &of(&m[0])))
                {
                    Some(m) => m.push(o),
                    None => members.push(vec![o]),
                }
            }
            let takes: Vec<u32> = sources.iter().map(|m| mana_taken_by(s, m)).collect();
            // A mana ability whose own cost names objects ("Sacrifice a
            // creature: Add ...", `ManaSource::costs`) is only activated
            // beforehand (`moves::floats`), never tried in a payment; and so
            // is one that takes mana itself where there is a beforehand, with
            // each mana that could pay for it.
            let beforehand = s.pending.is_none() && s.priority == Some(player);
            let left_out = |i: usize| sources[i].names_objects() || (beforehand && takes[i] > 0);
            let classes = members
                .into_iter()
                .map(|members| {
                    let mut uses = uses(s, &sources, &vars, &members[0]);
                    uses.retain(|u| !u.iter().any(|&(i, _)| left_out(members[0][i])));
                    let mut class = Class {
                        members,
                        uses,
                        picks: vec![],
                        adds: OnceCell::new(),
                    };
                    class.picks = vec![OnceCell::new(); class.most() + 1];
                    class
                })
                .collect();
            let alone = vars
                .iter()
                .map(|v| v.iter().map(|_| OnceCell::new()).collect())
                .collect();
            let mut srcs = Sources {
                amounts: vec![None; sources.len()],
                sources,
                classes,
                vars,
                takes,
                alone,
                read,
            };
            srcs.measure(s, player);
            srcs
        })
    }

    /// Works out `amounts`, once per class (its members are interchangeable).
    fn measure(&mut self, s: &GameState, player: PlayerId) {
        let total = |s: &GameState| s.player(player).mana_pool.total() as usize;
        let mut amounts = vec![None; self.sources.len()];
        for class in &self.classes {
            for (k, &first) in class.members[0].iter().enumerate() {
                let Some(v) = self.vars[first].first() else {
                    continue;
                };
                let measured = self
                    .alone(s, player, first, 0)
                    .map(|alone| total(&alone.after).saturating_sub(total(s)))
                    .filter(|n| *n > 0);
                // One that takes mana itself adds what's left of it, at
                // most. (Any other whose activation alone can't be measured
                // is unknown.)
                let measured = measured.or_else(|| {
                    let rich = rich(s, player);
                    let alone = activated(&rich, player, &self.sources[first], v)?;
                    Some(total(&alone.after).saturating_sub(total(&rich)))
                });
                for m in &class.members {
                    amounts[m[k]] = measured;
                }
            }
        }
        self.amounts = amounts;
    }

    /// `s`, the state they're the sources in, after source `i` is activated
    /// on its own in its `v`th way, if that asks nothing.
    fn alone(&self, s: &GameState, player: PlayerId, i: usize, v: usize) -> Option<&Alone> {
        self.alone[i][v]
            .get_or_init(|| activated(s, player, &self.sources[i], &self.vars[i][v]))
            .as_ref()
    }

    /// The same, if it also took no mana: then there's no other way to pay
    /// for it.
    pub fn for_free(
        &self,
        s: &GameState,
        player: PlayerId,
        i: usize,
        v: usize,
    ) -> Option<&GameState> {
        let alone = self.alone(s, player, i, v)?;
        alone.free.then_some(&alone.after)
    }

    /// Whether activating source `i` takes mana.
    pub fn takes_mana(&self, i: usize) -> bool {
        self.takes[i] > 0
    }

    /// One object's sources of each class of interchangeable ones.
    pub fn distinct(&self) -> impl Iterator<Item = usize> {
        self.classes
            .iter()
            .flat_map(|c| c.members[0].iter().copied())
    }

    /// What each use of a member of `class` adds: each activated on its own
    /// in `s`, the state they're the sources in.
    fn adds<'a>(&self, s: &GameState, player: PlayerId, class: &'a Class) -> &'a [Adds] {
        class.adds.get_or_init(|| {
            let units = s.player(player).mana_pool.units.len();
            let events = s.history.this_turn.len();
            // Of each source alone, by variant: the types, and the state
            // after as if all the mana added were colorless, with what's new
            // in the turn's history if it may be read.
            let alone: Vec<Vec<Option<Typeless>>> = class.members[0]
                .iter()
                .map(|&i| {
                    let after = |v| {
                        // (What one adds that takes mana itself depends on
                        // what the pool holds by then.)
                        let mut after = self.for_free(s, player, i, v)?.clone();
                        after.log = s.log.clone();
                        let new = &after.history.this_turn.unnoted()[events..];
                        if !new.iter().any(|e| self.read.events.has(e.kind())) {
                            after.history = s.history.clone();
                        }
                        let pool = &mut after.players[player.0 as usize].mana_pool;
                        let added = types_of(&pool.units[units..]);
                        for unit in &mut pool.units[units..] {
                            unit.kind = ManaType::Colorless;
                        }
                        Some((added, after))
                    };
                    (0..self.vars[i].len()).map(after).collect()
                })
                .collect();
            let of = |&(i, v): &(usize, usize)| alone[i][v].as_ref();
            let state = |used: &Use| match used[..] {
                [one] => of(&one).map(|(_, after)| after),
                _ => None,
            };
            let kind = |u: usize| {
                let this = state(&class.uses[u])?;
                (0..u).find(|&k| state(&class.uses[k]).is_some_and(|other| other == this))
            };
            let mut adds: Vec<Adds> = vec![];
            for (u, used) in class.uses.iter().enumerate() {
                let types: Option<Vec<_>> = used
                    .iter()
                    .map(|one| of(one).map(|(types, _)| types.clone()))
                    .collect();
                let types = types.map(|types| types.concat());
                let kind = kind(u);
                let same = |a: &Adds| Some(a.kind) == kind && a.types == types;
                adds.push(Adds {
                    again: adds.iter().any(same),
                    types,
                    kind: kind.unwrap_or(u),
                });
            }
            adds
        })
    }

    /// The mana `used` (a use of a class whose first member is `member`) adds.
    fn amount(&self, member: &[usize], used: &Use) -> Option<usize> {
        used.iter().map(|&(i, _)| self.amounts[member[i]]).sum()
    }

    /// The most mana a payment can use: the pool's, and every source's it
    /// may name. `None` if that isn't known, or some source's own cost names
    /// objects (`payments` leaves it out, and says so).
    pub fn most_mana(&self, s: &GameState, player: PlayerId) -> Option<usize> {
        if self.sources.iter().any(ManaSourceOption::names_objects) {
            return None;
        }
        let pool = s.player(player).mana_pool.total() as usize;
        self.classes.iter().try_fold(pool, |sum, class| {
            let mut most = 0;
            for used in &class.uses {
                most = most.max(self.amount(&class.members[0], used)?);
            }
            Some(sum + most * class.members.len())
        })
    }

    /// Whether `action`, a cast whose targets may still be missing, costs
    /// more mana than there is, whatever its targets.
    pub fn too_costly(&self, s: &GameState, action: &GameAction, taken: &ManaTaken) -> bool {
        let Some(cost) = taken.casting else {
            return false;
        };
        !cost.by_targets
            && cost.payable_with_life == 0
            && self.most_mana(s, action.player()).is_some_and(|most| {
                most < cost.mana as usize || self.of_wrong_types(s, action, &cost)
            })
    }

    /// Whether all the mana there is, of the types it may have, couldn't pay
    /// `cost`, which `action` casts a spell for.
    fn of_wrong_types(&self, s: &GameState, action: &GameAction, cost: &CastingCost) -> bool {
        let player = action.player();
        // Each mana by the types it may have: a source's all by every type
        // any use of it adds.
        let mut mana: Vec<Vec<(ManaType, bool)>> = types_of(&s.player(player).mana_pool.units)
            .into_iter()
            .map(|kind| vec![kind])
            .collect();
        for class in &self.classes {
            let mut kinds: Vec<(ManaType, bool)> = vec![];
            let mut most = 0;
            for used in self.adds(s, player, class) {
                let Some(types) = &used.types else {
                    return false;
                };
                most = most.max(types.len());
                kinds.extend(types);
            }
            kinds.sort_unstable();
            kinds.dedup();
            mana.extend(std::iter::repeat_n(kinds, most * class.members.len()));
        }
        // Unless an effect lets mana be spent as though it were of another
        // type, which takes longer to tell, one type is enough to look at.
        let short_of_one = ManaType::ALL.iter().any(|kind| {
            let of_it = |types: &&Vec<(ManaType, bool)>| types.iter().any(|(k, _)| k == kind);
            mana.iter().filter(of_it).count() < cost.of_one_type[kind.index()] as usize
        });
        short_of_one
            && total_cost(s, &without_sources(action)).is_some_and(|total| {
                let spends = |types: &Vec<(ManaType, bool)>| {
                    let spend = types
                        .iter()
                        .map(|(kind, snow)| total.may_spend(*kind, *snow));
                    spend.fold(0, |all, one| all | one)
                };
                let mana: Vec<MaySpend> = mana.iter().map(spends).collect();
                !total.could_be_paid_with(&mana, &[], 0, 0)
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

/// The mana that `src`'s own cost takes, as its text says.
fn mana_taken_by(s: &GameState, src: &ManaSourceOption) -> u32 {
    let abilities = s.ability_list(src.object);
    let Ability::Activated(ability) = &abilities[src.ability] else {
        return 0;
    };
    let mana = |cost: &Cost| match cost {
        Cost::Mana(mana) => mana.mana_value(),
        _ => 0,
    };
    ability.costs.iter().map(mana).sum()
}

/// `s` after `src` is activated on its own, in the way `v`, if that asks
/// nothing.
fn activated(
    s: &GameState,
    player: PlayerId,
    src: &ManaSourceOption,
    v: &Variant,
) -> Option<Alone> {
    let a = GameAction::activate(player, src.object, src.ability)
        .mana_choice(v.mana_choice)
        .payment(Payment {
            additional: v.extra.clone(),
            ..Payment::default()
        })
        .build();
    let (after, taken) = mana_taken(|| apply(s, a, &flags()));
    let none = ManaNeeded {
        least: 0,
        exactly: true,
    };
    Some(Alone {
        after: after.ok().filter(|after| after.pending.is_none())?,
        free: taken.paid == Some(none),
    })
}

/// Every distinct payment for `action` (whose other choices are set): the
/// actions `apply` accepts, with the states it returns. The symbols of its
/// cost that may be paid with 2 life (rule 107.4f) are paid so in every way.
/// `srcs`: the acting player's sources in `s`. `cost`: what's known of the
/// cost of the spell it casts, whatever its targets. `tried`: `action`
/// `unaided`, if that was tried already.
pub fn payments(
    s: &GameState,
    srcs: &Sources,
    action: &GameAction,
    cost: Option<&CastingCost>,
    tried: Option<Attempt>,
    gaps: &mut Gaps,
) -> Vec<(GameAction, GameState)> {
    let _t = crate::prof::time(9);
    let player = action.player();
    let sources = &srcs.sources;
    let classes = &srcs.classes;
    let left_out = sources.iter().any(ManaSourceOption::names_objects);
    let pool_total = s.player(player).mana_pool.total() as usize;
    let first = tried.unwrap_or_else(|| unaided(s, action));
    let payable = match cost {
        Some(c) if !c.by_targets && c.payable_with_life == 0 => vec![],
        _ => first.1.life_payable.clone().unwrap_or_default(),
    };
    debug_assert_eq!(payable, life_payable_symbols(s, action));
    let lifes = life_choices(&payable);
    // Paying no life, it's that action.
    let mut first = Some(first);
    let mut try_unaided = |life: &[ManaSymbol], action: &GameAction| {
        let tried = first.take_if(|_| life.is_empty());
        tried.unwrap_or_else(|| unaided(s, action))
    };
    let mut out: Vec<(GameAction, GameState)> = vec![];
    // With no mana and nothing to make any, what's payable needs none.
    if sources.is_empty() && pool_total == 0 {
        for life in &lifes {
            let mut a = paying_life_for(action, life, &payable);
            let p = payment_mut(&mut a).expect("an action with a payment");
            p.mana_sources.clear();
            if let (Ok(after), _) = try_unaided(life, &a) {
                out.push((a, after));
            }
        }
        return out;
    }
    let most_mana = srcs.most_mana(s, player);
    // How many mana the costs take: the fewest that pay them, and the most.
    let mut needs: Vec<Option<RangeInclusive<usize>>> = vec![];
    let mut tried = 0;
    for life in &lifes {
        let a0 = paying_life_for(action, life, &payable);
        // First with no source tapped. A refusal for any reason but the
        // payment, or for more mana than there is, means no payment makes
        // the action legal.
        let (unaided, taken) = try_unaided(life, &a0);
        let hopeless = match &unaided {
            Ok(_) => false,
            Err(e) if !is_unpaid(e) => matches!(
                a0,
                GameAction::CastSpell { .. } | GameAction::ActivateAbility { .. }
            ),
            Err(_) => most_mana
                .zip(taken.short_of.as_ref())
                .is_some_and(|(most, short)| most < short.fewest()),
        };
        if hopeless {
            needs.push(Some(usize::MAX..=usize::MAX));
            continue;
        }
        // The mana the costs need: known from that try if they take one
        // number of mana, whichever pays, or it's a spell (whose mana is paid
        // at once, so what the pool fell short of is all of it); else found
        // by paying from a pool holding plenty of every type.
        let cost = taken
            .short_of
            .filter(|_| matches!(a0, GameAction::CastSpell { .. }));
        let known = match (&unaided, &cost) {
            (Ok(_), _) => taken
                .paid
                .filter(|paid| paid.exactly)
                .map(|paid| paid.least as usize..=paid.least as usize),
            (Err(_), Some(cost)) => Some(cost.fewest()..=cost.most()),
            _ => None,
        };
        let mut unaided = Some(unaided);
        let needed = match known {
            Some(n) => Ok(n),
            None => {
                let _t = crate::prof::time(14);
                mana_needed(s, &a0)
            }
        };
        let needed = match needed {
            Ok(n) => Some(n),
            Err(Probe::Unpaid) => None,
            Err(Probe::Illegal) => {
                needs.push(Some(usize::MAX..=usize::MAX));
                continue;
            }
        };
        needs.push(needed.clone());
        if left_out && needed != Some(0..=0) {
            gaps.add("mana ability whose cost names objects, while paying (beforehand only)");
        }
        // A minimal payment taps at most as many sources as the mana the
        // cost needs, and the sources' own costs: each source pays at least
        // one of it, or it could be left out.
        let own: u32 = srcs.takes.iter().sum();
        let most = needed.as_ref().map_or(sources.len(), |n| {
            (n.end() + own as usize).min(sources.len())
        });
        let pool: Vec<(ManaType, bool)> = types_of(&s.player(player).mana_pool.units);
        // How many of each class are used in the payments found that leave no
        // mana over, by kind (`Adds::kind`): one with other types is no other
        // payment.
        let mut spent: Vec<Vec<Vec<usize>>> = vec![];
        let mut found: Vec<Vec<Vec<usize>>> = vec![];
        let mut stop = false;
        for size in 0..=most {
            let mut picks: Vec<&[usize]> = vec![];
            enumerate(classes, size, &mut picks, &mut |combo: &[&[usize]]| {
                if stop {
                    return;
                }
                let used = || {
                    classes
                        .iter()
                        .zip(combo)
                        .flat_map(|(class, pick)| pick.iter().map(move |&u| (class, u)))
                };
                let again = |(class, u): (&Class, usize)| {
                    class.members[0].len() > 1 && srcs.adds(s, player, class)[u].again
                };
                if used().any(again) {
                    return;
                }
                // Not enough mana in all: can't pay.
                let mut left_over = true;
                if let Some(n) = &needed {
                    let total = used().try_fold(pool_total, |total, (class, u)| {
                        Some(total + srcs.amount(&class.members[0], &class.uses[u])?)
                    });
                    if total.is_some_and(|t| t < *n.start()) {
                        return;
                    }
                    left_over = total.is_none_or(|t| *n != (t..=t));
                }
                // Nor with mana of the wrong types.
                if let Some(cost) = &cost {
                    let mana = used().try_fold(pool.clone(), |mut mana, (class, u)| {
                        mana.extend(srcs.adds(s, player, class)[u].types.as_ref()?);
                        Some(mana)
                    });
                    let mana: Option<Vec<MaySpend>> = mana.map(|mana| {
                        mana.into_iter()
                            .map(|(kind, snow)| cost.may_spend(kind, snow))
                            .collect()
                    });
                    if mana.is_some_and(|mana| !cost.could_be_paid_with(&mana, &[], 0, 0)) {
                        return;
                    }
                }
                if found.iter().any(|f| {
                    let mut classes = classes.iter().zip(combo).zip(f);
                    classes.all(|((class, more), fewer)| class.covers(more, fewer))
                }) {
                    return;
                }
                let this: Vec<Vec<usize>> = combo.iter().map(|pick| pick.to_vec()).collect();
                let by_types = !left_over
                    && !srcs.read.types
                    && cost.as_ref().is_some_and(UnpaidMana::spends_as_is);
                let kinds: Vec<Vec<usize>> = match by_types {
                    false => vec![],
                    true => classes
                        .iter()
                        .zip(combo)
                        .map(|(class, pick)| {
                            let kind = |&u: &usize| srcs.adds(s, player, class)[u].kind;
                            let mut kinds: Vec<usize> = pick.iter().map(kind).collect();
                            kinds.sort_unstable();
                            kinds
                        })
                        .collect(),
                };
                if by_types && spent.contains(&kinds) {
                    found.push(this);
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
                for (class, pick) in classes.iter().zip(combo) {
                    for (member, &u) in class.members.iter().zip(*pick) {
                        for &(i, v) in &class.uses[u] {
                            let src = &sources[member[i]];
                            let var = &srcs.vars[class.members[0][i]][v];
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
                }
                // Those that take mana themselves once the others made it.
                p.mana_sources.sort_by_key(|m| {
                    let is =
                        |src: &ManaSourceOption| (src.object, src.ability) == (m.source, m.ability);
                    sources.iter().position(is).map(|i| srcs.takes[i])
                });
                let taking = used().flat_map(|(class, u)| {
                    let member = &class.members[0];
                    class.uses[u].iter().map(|&(i, _)| srcs.takes[member[i]])
                });
                if taking.filter(|&takes| takes > 0).count() > 1 {
                    gaps.add("mana abilities that take mana, while paying (one order)");
                }
                let tried = match unaided.take_if(|_| size == 0) {
                    Some(unaided) => unaided,
                    None => apply(s, a.clone(), &flags()),
                };
                if let Ok(after) = tried {
                    found.push(this);
                    if by_types {
                        spent.push(kinds);
                    }
                    // Mana left over: which of the pool's units pay is
                    // the player's choice too (rule 106.4), each
                    // distinct choice by unit content.
                    if let Some(n) = &needed {
                        for (b, after_b) in pool_choices(s, &a, &after, n, srcs.read.types) {
                            out.push((b, after_b));
                        }
                    }
                    out.push((a, after));
                }
            });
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
        let kinds = kinds(&pool.units, srcs.read.types);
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
                    let need = needs.get(li).and_then(Option::as_ref);
                    if total == 0 || need.is_some_and(|need| !need.contains(&total)) {
                        continue;
                    }
                    let mut a = paying_life_for(action, life, &payable);
                    let p = payment_mut(&mut a).expect("an action with a payment");
                    p.mana_sources.clear();
                    let chosen_for_them = a.clone();
                    payment_mut(&mut a).expect("a payment").pool = Some(units.clone());
                    let Ok(after) = apply(s, a.clone(), &flags()) else {
                        continue;
                    };
                    // Those the engine takes by itself are no other choice.
                    let left = |s: &GameState| s.player(player).mana_pool.units.clone();
                    let again = |(b, by_itself): &(GameAction, GameState)| {
                        *b == chosen_for_them && left(by_itself) == left(&after)
                    };
                    if !out.iter().any(again) {
                        out.push((a, after));
                    }
                }
            }
        }
    }
    out
}

/// `paid` (a payment with mana sources that `apply` accepts, leading to
/// `paid_after`) with each
/// other choice of the units that pay its `needed` mana, when its sources
/// leave mana over and the pool then holds units of two or more kinds: the
/// pool the sources make is found by activating them in order on a copy.
fn pool_choices(
    s: &GameState,
    paid: &GameAction,
    paid_after: &GameState,
    needed: &RangeInclusive<usize>,
    types_read: bool,
) -> Vec<(GameAction, GameState)> {
    let mut a = paid.clone();
    let Some(p) = payment_mut(&mut a) else {
        return vec![];
    };
    if p.mana_sources.is_empty() || *needed.end() == 0 {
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
    if units.len() <= *needed.start() {
        return vec![];
    }
    let left = |after: &GameState| after.player(player).mana_pool.units.clone();
    let kinds = kinds(units, types_read);
    if kinds.len() < 2 {
        return vec![];
    }
    let picks: Vec<Vec<usize>> = kinds.iter().map(|(_, v)| (0..=v.len()).collect()).collect();
    let mut out = vec![];
    for counts in crate::gaps::product(&picks) {
        if !needed.contains(&counts.iter().sum()) {
            continue;
        }
        let mut chosen: Vec<usize> = vec![];
        for (j, &c) in counts.iter().enumerate() {
            chosen.extend(kinds[j].1.iter().take(c));
        }
        chosen.sort_unstable();
        let mut b = paid.clone();
        payment_mut(&mut b).expect("a payment").pool = Some(chosen);
        if let Ok(after) = apply(s, b.clone(), &flags())
            && left(&after) != left(paid_after)
        {
            out.push((b, after));
        }
    }
    out
}

/// Every way to use `size` sources in all: a pick of each class's
/// (`Class::picks`), after those in `picks`.
fn enumerate<'a>(
    classes: &'a [Class],
    size: usize,
    picks: &mut Vec<&'a [usize]>,
    f: &mut dyn FnMut(&[&'a [usize]]),
) {
    let Some(class) = classes.get(picks.len()) else {
        if size == 0 {
            f(picks);
        }
        return;
    };
    let rest: usize = classes[picks.len() + 1..].iter().map(Class::most).sum();
    for here in size.saturating_sub(rest)..=size.min(class.most()) {
        for pick in class.picks(here) {
            picks.push(pick);
            enumerate(classes, size - here, picks, f);
            picks.pop();
        }
    }
}

/// What trying an action gave, and what that told of the mana it takes.
pub type Attempt = (Result<GameState, InvalidAction>, ManaTaken);

/// `action` tried with what's in the pool.
pub fn unaided(s: &GameState, action: &GameAction) -> Attempt {
    let a = without_sources(action);
    mana_taken(|| apply(s, a, &flags()))
}

/// `action` paid for with what's in the pool.
fn without_sources(action: &GameAction) -> GameAction {
    let mut a = action.clone();
    if let Some(p) = payment_mut(&mut a) {
        p.mana_sources.clear();
        p.pool = None;
    }
    a
}

/// Whether an action was refused for its payment.
fn is_unpaid(e: &InvalidAction) -> bool {
    matches!(
        e,
        InvalidAction::CannotPayCost { .. } | InvalidAction::AlreadyTapped { .. }
    )
}

/// `s` with plenty of every type of mana in the player's pool.
fn rich(s: &GameState, player: PlayerId) -> GameState {
    let mut rich = s.clone();
    for t in ManaType::ALL {
        rich.player_mut(player).mana_pool.add(t, 40);
    }
    rich
}

/// `action` tried with a pool holding plenty of every type of mana: the
/// fewest and the most mana that would pay its costs, or the engine's
/// refusal.
fn probe(s: &GameState, action: &GameAction) -> Result<RangeInclusive<usize>, InvalidAction> {
    let player = action.player();
    let rich = rich(s, player);
    let before = rich.player(player).mana_pool.total();
    let mut a = action.clone();
    if let Some(p) = payment_mut(&mut a) {
        p.mana_sources.clear();
        p.pool = None;
    }
    let (after, taken) = mana_taken(|| apply(&rich, a, &crate::play::flags()));
    let left = after?.player(player).mana_pool.total();
    let spent = before.saturating_sub(left) as usize;
    // Rule 107.4e: a monocolored hybrid symbol takes one or two.
    let fixed = taken.paid.is_some_and(|paid| paid.exactly);
    Ok(spent..=if fixed { spent } else { 2 * spent })
}

/// Why the rich-pool probe failed.
enum Probe {
    /// A payment problem: mana restricted to some sources, say; the sources
    /// may still pay.
    Unpaid,
    /// Anything else: no payment makes the action legal.
    Illegal,
}

/// The mana `action`'s costs need: what a pool holding plenty of every type
/// tells of them.
fn mana_needed(s: &GameState, action: &GameAction) -> Result<RangeInclusive<usize>, Probe> {
    match probe(s, action) {
        Ok(n) => Ok(n),
        Err(e) if is_unpaid(&e) => Err(Probe::Unpaid),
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
