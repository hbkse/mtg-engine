//! Paying mana in a cost with permanents instead: tapping them (convoke
//! 702.51, improvise 702.126, waterbend 701.67, "you may tap an untapped
//! creature rather than pay that mana" 602.1e) or exiling cards (delve
//! 702.66). One machinery for all of them: the payment names the objects
//! (`AdditionalCost::Convoke`, `Improvise`, `Waterbend`, `Delve`, or
//! `Tap` for 602.1e), they're checked against the cost once it's
//! determined (702.51b, 702.126b: after the total cost is locked in), each
//! takes the place of one mana it may pay, and they're tapped or exiled as
//! the costs are paid (601.2h). Nothing changes until then.
//!
//! Rules embodied here:
//! - 702.51a / 702.51c: each creature tapped for convoke pays for {1} or one
//!   mana of its color; it "convoked" the spell.
//! - 702.126a: each artifact tapped for improvise pays for {1}.
//! - 702.66a: each card exiled from the graveyard for delve pays for {1}.
//! - 701.67a / 701.67b: each artifact or creature tapped while paying a
//!   waterbend cost pays for {1} of that cost's generic mana, and only of
//!   that cost's, even when it's part of a larger total cost.
//! - 602.1e: an ability that changes how its whole activation cost may be
//!   paid ("for each mana in this ability's activation cost, you may tap an
//!   untapped creature you control rather than pay that mana").

use crate::ability::{Ability, Cost, Keyword};
use crate::action::{AdditionalCost, Payment};
use crate::engine::{history, status, zones};
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{Color, ManaCost, ManaSymbol};
use crate::state::GameState;
use crate::zone::Zone;

/// What a permanent must be to be tapped for a way of paying.
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum Tappable {
    /// Convoke (702.51a), 602.1e.
    Creature,
    /// Improvise (702.126a).
    Artifact,
    /// Waterbend (701.67a).
    ArtifactOrCreature,
}

fn bad(reason: crate::i18n::Message) -> InvalidAction {
    InvalidAction::CannotPayCost { reason }
}

/// Whether `id` is an untapped permanent `player` controls of that kind
/// (rule 701.26a: only an untapped permanent can be tapped to pay).
pub(crate) fn can_tap(s: &GameState, player: PlayerId, id: ObjectId, kind: Tappable) -> bool {
    let untapped_mine = s
        .object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.controller == player && !o.tapped);
    untapped_mine
        && s.characteristics_arc(id).is_some_and(|c| match kind {
            Tappable::Creature => c.is_creature(),
            Tappable::Artifact => c.has_type(crate::card::CardType::Artifact),
            Tappable::ArtifactOrCreature => {
                c.is_creature() || c.has_type(crate::card::CardType::Artifact)
            }
        })
}

/// The objects a payment names to pay with, by way of paying.
#[derive(Default)]
pub(crate) struct Named {
    pub convoke: Vec<ObjectId>,
    pub improvise: Vec<ObjectId>,
    pub waterbend: Vec<ObjectId>,
    pub delve: Vec<ObjectId>,
}

impl Named {
    pub fn of(payment: &Payment) -> Named {
        let mut n = Named::default();
        for c in &payment.additional {
            match c {
                AdditionalCost::Convoke(ids) => n.convoke.extend(ids),
                AdditionalCost::Improvise(ids) => n.improvise.extend(ids),
                AdditionalCost::Waterbend(ids) => n.waterbend.extend(ids),
                AdditionalCost::Delve(ids) => n.delve.extend(ids),
                _ => {}
            }
        }
        n
    }

    fn tapped(&self) -> impl Iterator<Item = &ObjectId> {
        self.convoke
            .iter()
            .chain(&self.improvise)
            .chain(&self.waterbend)
    }
}

/// Every object a payment names to tap or exile for any of its costs, once
/// each: a permanent tapped (701.26a) or a card exiled pays for only one
/// thing.
pub(crate) fn check_distinct(payment: &Payment) -> Result<(), InvalidAction> {
    let mut all: Vec<ObjectId> = vec![];
    for c in &payment.additional {
        match c {
            AdditionalCost::Convoke(ids)
            | AdditionalCost::Improvise(ids)
            | AdditionalCost::Waterbend(ids)
            | AdditionalCost::Delve(ids)
            | AdditionalCost::Teamwork(ids)
            | AdditionalCost::Conspire(ids)
            | AdditionalCost::Tap(ids) => all.extend(ids),
            // Rule 702.180a: the creature tapped for harmonize.
            AdditionalCost::Harmonize(id) => all.push(*id),
            _ => {}
        }
    }
    let n = all.len();
    all.sort();
    all.dedup();
    if all.len() != n {
        return Err(bad(crate::i18n::msg!("errors-tap-pay-once")));
    }
    Ok(())
}

/// Whether the permanents a spell's payment names to tap (convoke,
/// improvise, waterbend) are untapped permanents of the right kind its
/// caster controls, and the cards named for delve are in their graveyard.
/// Checked as the total cost is determined and again once mana abilities
/// have been activated (rules 601.2g-h: a creature tapped for mana can't
/// then be tapped for convoke).
pub(crate) fn check_named_objects(
    s: &GameState,
    player: PlayerId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    let named = Named::of(payment);
    let _layers = s.layer_session();
    for (ids, kind, what) in [
        (&named.improvise, Tappable::Artifact, "improvise"),
        (&named.waterbend, Tappable::ArtifactOrCreature, "waterbend"),
        (&named.convoke, Tappable::Creature, "convoke"),
    ] {
        if let Some(id) = ids.iter().find(|id| !can_tap(s, player, **id, kind)) {
            return Err(bad(crate::i18n::msg!(
                "errors-cant-tap-for",
                object = id.to_string(),
                way = what
            )));
        }
    }
    if let Some(id) = named
        .delve
        .iter()
        .find(|id| !s.player(player).graveyard.contains(id))
    {
        return Err(bad(crate::i18n::msg!(
            "errors-not-in-graveyard",
            object = id.to_string()
        )));
    }
    Ok(())
}

/// Removes `n` generic mana from `cost`, at most `max` of it (701.67b);
/// `what` names the way of paying for the error (a selector of
/// `errors-tap-pay-too-many`: "improvise", "waterbend", "delve").
fn pay_generic(cost: &mut ManaCost, n: u32, max: u32, what: &str) -> Result<(), InvalidAction> {
    if n > max || n > cost.generic() {
        return Err(bad(crate::i18n::msg!(
            "errors-tap-pay-too-many",
            way = what
        )));
    }
    crate::engine::casting::reduce_generic(cost, n);
    Ok(())
}

/// Rule 107.3: an X in a cost is the value chosen for it; a waterbend
/// cost's X is generic mana its tapped permanents may pay (701.67a).
pub(crate) fn with_x(cost: &ManaCost, x: u32) -> ManaCost {
    let mut generic = 0;
    let mut out = ManaCost::default();
    for sym in &cost.symbols {
        match sym {
            ManaSymbol::X => generic += x,
            ManaSymbol::Generic(n) => generic += n,
            other => out.symbols.push(*other),
        }
    }
    if generic > 0 {
        out.symbols.insert(0, ManaSymbol::Generic(generic));
    }
    out
}

/// Rules 702.51a-b, 702.126a-b, 702.66a-b and 701.67b: once the total cost
/// of a spell with `abilities` (as it's cast, 610.5: granted keywords
/// count) is determined, the permanents and cards the payment names pay
/// their part of it. `waterbend_generic` is the generic mana of the
/// spell's waterbend costs, the only mana waterbending may pay (701.67b).
/// Returns the cost left to pay with mana; nothing is tapped or exiled yet.
pub(crate) fn reduce_spell_cost(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    cost: ManaCost,
    payment: &Payment,
    waterbend_generic: u32,
) -> Result<ManaCost, InvalidAction> {
    let named = Named::of(payment);
    if named.tapped().next().is_none() && named.delve.is_empty() {
        return Ok(cost);
    }
    check_distinct(payment)?;
    // Rules 702.51a / 702.126a / 702.66a: only a spell with the keyword (as
    // it's cast, given by a static or a "next spell" effect) pays this way;
    // 702.51d / 702.126c / 702.66c: one instance is as good as many.
    let has = |k: Keyword| abilities.contains(&Ability::Keyword(k));
    if !named.convoke.is_empty() && !has(Keyword::Convoke) {
        return Err(bad(crate::i18n::msg!("errors-no-convoke")));
    }
    if !named.improvise.is_empty() && !has(Keyword::Improvise) {
        return Err(bad(crate::i18n::msg!("errors-no-improvise")));
    }
    if !named.delve.is_empty() && !has(Keyword::Delve) {
        return Err(bad(crate::i18n::msg!("errors-no-delve")));
    }
    if !named.waterbend.is_empty() && waterbend_generic == 0 {
        return Err(bad(crate::i18n::msg!("errors-no-waterbend-to-tap")));
    }
    check_named_objects(s, player, payment)?;
    let mut cost = cost;
    // Rule 701.67b: waterbending pays only the waterbend cost's generic mana.
    pay_generic(
        &mut cost,
        named.waterbend.len() as u32,
        waterbend_generic,
        "waterbend",
    )?;
    // Rule 702.126a: each artifact pays for {1}.
    pay_generic(
        &mut cost,
        named.improvise.len() as u32,
        u32::MAX,
        "improvise",
    )?;
    // Rule 702.66a: each exiled card pays for {1}.
    pay_generic(&mut cost, named.delve.len() as u32, u32::MAX, "delve")?;
    convoke(s, &named.convoke, cost)
}

/// Rule 702.51a: each creature pays for one mana it can pay: colored mana
/// of one of its colors, or generic. Colored mana is matched first (as much
/// of it as possible, by Kuhn's augmenting paths), the other creatures pay
/// generic mana; this leaves the least colored mana to pay.
fn convoke(s: &GameState, tapped: &[ObjectId], cost: ManaCost) -> Result<ManaCost, InvalidAction> {
    if tapped.is_empty() {
        return Ok(cost);
    }
    // One entry per mana: `None` for generic, else the colors that pay it.
    let mut units: Vec<Option<Vec<Color>>> = vec![];
    let mut rest = ManaCost::default();
    for sym in &cost.symbols {
        match sym {
            ManaSymbol::Generic(n) => units.extend((0..*n).map(|_| None)),
            // Rule 107.4f: a Phyrexian symbol left to pay (not paid with
            // life) is paid with mana of its color, a hybrid Phyrexian one
            // with either.
            ManaSymbol::Colored(c) | ManaSymbol::Phyrexian(c) => units.push(Some(vec![*c])),
            ManaSymbol::Hybrid(a, b) | ManaSymbol::HybridPhyrexian(a, b) => {
                units.push(Some(vec![*a, *b]))
            }
            other => rest.symbols.push(*other),
        }
    }
    let colors: Vec<Vec<Color>> = tapped
        .iter()
        .map(|id| {
            s.characteristics_arc(*id)
                .map(|c| c.colors.clone())
                .unwrap_or_default()
        })
        .collect();
    let colored: Vec<Vec<Color>> = units.iter().flatten().cloned().collect();
    let mut generic = units.iter().filter(|u| u.is_none()).count() as u32;
    let can_pay =
        |creature: usize, unit: usize| colored[unit].iter().any(|c| colors[creature].contains(c));
    let mut owner: Vec<Option<usize>> = vec![None; colored.len()];
    fn augment(
        c: usize,
        seen: &mut Vec<bool>,
        owner: &mut Vec<Option<usize>>,
        can_pay: &dyn Fn(usize, usize) -> bool,
    ) -> bool {
        for u in 0..owner.len() {
            if can_pay(c, u) && !seen[u] {
                seen[u] = true;
                if owner[u].is_none_or(|o| augment(o, seen, owner, can_pay)) {
                    owner[u] = Some(c);
                    return true;
                }
            }
        }
        false
    }
    let mut paying_generic = 0;
    for c in 0..tapped.len() {
        let mut seen = vec![false; colored.len()];
        if !augment(c, &mut seen, &mut owner, &can_pay) {
            paying_generic += 1;
        }
    }
    if paying_generic > generic {
        return Err(bad(crate::i18n::msg!("errors-tap-too-many-creatures")));
    }
    generic -= paying_generic;
    for (cs, paid) in colored.into_iter().zip(owner) {
        if paid.is_none() {
            rest.symbols.push(if cs.len() == 1 {
                ManaSymbol::Colored(cs[0])
            } else {
                ManaSymbol::Hybrid(cs[0], cs[1])
            });
        }
    }
    if generic > 0 {
        rest.symbols.insert(0, ManaSymbol::Generic(generic));
    }
    Ok(rest)
}

/// Rules 601.2h, 702.51c, 702.126a, 701.67a, 702.66a: the permanents named
/// tap and the cards named are exiled, each its own event (603.2c).
pub(crate) fn tap_and_exile(s: &mut GameState, payment: &Payment) -> Vec<ObjectId> {
    let named = Named::of(payment);
    let tapped: Vec<ObjectId> = named.tapped().copied().collect();
    if !tapped.is_empty() {
        history::new_group(s);
        for id in tapped {
            status::tap(s, id);
        }
    }
    let mut delved = vec![];
    if !named.delve.is_empty() {
        history::new_group(s);
        for id in named.delve {
            delved.extend(zones::move_object(s, id, Zone::Exile));
        }
    }
    delved
}

/// What tapping permanents pays of an activated ability's costs.
pub(crate) struct AbilityCosts {
    /// The costs left: waterbend costs turned into the mana left to pay.
    pub costs: Vec<Cost>,
    /// The payment without the permanents tapped this way.
    pub payment: Payment,
    /// The permanents to tap.
    pub tap: Vec<ObjectId>,
    /// Whether the costs include a waterbend cost (701.67c: paying it is
    /// waterbending, however it's paid).
    pub waterbends: bool,
}

/// Rules 602.1e and 701.67a-b: the permanents an activation's payment names
/// pay for their part of its costs: with `Cost::MayTapCreaturesForMana`,
/// creatures named in `AdditionalCost::Tap` each pay {1} of its generic
/// mana; for a `Cost::Waterbend`, artifacts and creatures named in
/// `AdditionalCost::Waterbend` each pay {1} of that cost's generic mana
/// (its X being `x`). Nothing is tapped yet.
pub(crate) fn reduce_ability_costs(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    costs: &[Cost],
    payment: &Payment,
    x: u32,
) -> Result<AbilityCosts, InvalidAction> {
    let may_tap_creatures = costs.contains(&Cost::MayTapCreaturesForMana);
    let waterbends = costs.iter().any(|c| matches!(c, Cost::Waterbend(_)));
    let creatures: Vec<ObjectId> = if may_tap_creatures {
        payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::Tap(ids) => Some(ids.clone()),
                _ => None,
            })
            .flatten()
            .collect()
    } else {
        vec![]
    };
    let waterbenders = Named::of(payment).waterbend;
    if !waterbenders.is_empty() && !waterbends {
        return Err(bad(crate::i18n::msg!("errors-no-waterbend-ability")));
    }
    check_distinct(payment)?;
    // Rule 701.26a: a permanent whose {T} (or {Q}) is part of the cost is
    // tapped (or untapped) for that; it can't also be tapped in place of
    // mana.
    if costs.iter().any(|c| matches!(c, Cost::Tap | Cost::Untap))
        && creatures
            .iter()
            .chain(&waterbenders)
            .any(|id| *id == source)
    {
        return Err(bad(crate::i18n::msg!(
            "errors-tapped-for-tap-symbol",
            card = crate::error::object_name(s, source)
        )));
    }
    let _layers = s.layer_session();
    if let Some(id) = creatures
        .iter()
        .find(|id| !can_tap(s, player, **id, Tappable::Creature))
    {
        return Err(bad(crate::i18n::msg!(
            "errors-cant-tap-to-pay",
            object = id.to_string()
        )));
    }
    if let Some(id) = waterbenders
        .iter()
        .find(|id| !can_tap(s, player, **id, Tappable::ArtifactOrCreature))
    {
        return Err(bad(crate::i18n::msg!(
            "errors-cant-tap-for",
            object = id.to_string(),
            way = "waterbend"
        )));
    }
    let mut costs = costs.to_vec();
    let mut left = creatures.len() as u32;
    let mut benders = waterbenders.len() as u32;
    for cost in &mut costs {
        match cost {
            // Rule 701.67b: only the waterbend cost's generic mana.
            Cost::Waterbend(mana) => {
                let mut mana = with_x(mana, x);
                let cut = benders.min(mana.generic());
                crate::engine::casting::reduce_generic(&mut mana, cut);
                benders -= cut;
                *cost = Cost::Mana(mana);
            }
            Cost::Mana(_) => {}
            _ => continue,
        }
        if let Cost::Mana(mana) = cost {
            let cut = left.min(mana.generic());
            crate::engine::casting::reduce_generic(mana, cut);
            left -= cut;
        }
    }
    if left > 0 {
        return Err(bad(crate::i18n::msg!("errors-more-creatures-than-mana")));
    }
    if benders > 0 {
        return Err(bad(crate::i18n::msg!(
            "errors-tap-pay-too-many",
            way = "waterbend"
        )));
    }
    let mut payment = payment.clone();
    payment.additional.retain(|c| {
        !matches!(c, AdditionalCost::Waterbend(_))
            && !(may_tap_creatures && matches!(c, AdditionalCost::Tap(_)))
    });
    let tap = creatures.into_iter().chain(waterbenders).collect();
    Ok(AbilityCosts {
        costs,
        payment,
        tap,
        waterbends,
    })
}

/// Rules 701.67a-b: for a cost paid as an effect resolves (118.12), the
/// artifacts and creatures the payment names for a waterbend cost pay {1}
/// each of its generic mana. Returns the mana left and the permanents to
/// tap; a payment naming permanents for anything else is refused.
pub(crate) fn reduce_resolution_cost(
    s: &GameState,
    player: PlayerId,
    mana: &ManaCost,
    payment: &Payment,
    waterbend: bool,
) -> Result<(ManaCost, Vec<ObjectId>), InvalidAction> {
    let named = Named::of(payment);
    if payment
        .additional
        .iter()
        .any(|c| !matches!(c, AdditionalCost::Waterbend(_)))
    {
        return Err(bad(crate::i18n::msg!("errors-only-mana")));
    }
    if named.waterbend.is_empty() {
        return Ok((mana.clone(), vec![]));
    }
    if !waterbend {
        return Err(bad(crate::i18n::msg!("errors-not-waterbend-cost")));
    }
    check_distinct(payment)?;
    let _layers = s.layer_session();
    if let Some(id) = named
        .waterbend
        .iter()
        .find(|id| !can_tap(s, player, **id, Tappable::ArtifactOrCreature))
    {
        return Err(bad(crate::i18n::msg!(
            "errors-cant-tap-for",
            object = id.to_string(),
            way = "waterbend"
        )));
    }
    let mut mana = mana.clone();
    let n = named.waterbend.len() as u32;
    pay_generic(&mut mana, n, n, "waterbend")?;
    Ok((mana, named.waterbend))
}
