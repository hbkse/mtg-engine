//! Conspire (rule 702.78): "As an additional cost to cast this spell, you
//! may tap two untapped creatures you control that each share a color with
//! it" and "When you cast this spell, if its conspire cost was paid, copy
//! it. If the spell has any targets, you may choose new targets for the
//! copy" (702.78a).
//!
//! Built like casualty (702.153): the two creatures are named in the
//! payment (`AdditionalCost::Conspire`; the tap-to-pay machinery's check
//! that each permanent pays for one thing only), checked and tapped with
//! the other costs (601.2h) through `mechanics::declared_costs` /
//! `pay_declared_costs`; a spell cast with it paid gets the "when you cast
//! this spell, copy it" ability as it becomes cast (so the intervening "if"
//! holds by construction), which triggers with the rest (601.2i). A granted
//! conspire ("each noncreature spell you cast has conspire", 610.5) is
//! among the spell's abilities as it's cast. Rule 702.78b: each instance is
//! paid (with two creatures of its own) and copies the spell on its own.

use crate::ability::{Ability, Trigger};
use crate::action::{AdditionalCost, Payment};
use crate::effect::{Effect, Objects};
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::Color;
use crate::state::GameState;

impl Ability {
    /// Conspire (rule 702.78a).
    pub fn conspire() -> Ability {
        Ability::Conspire
    }
}

/// Rule 702.78a: an untapped creature `player` controls that shares a
/// color with a spell of these `colors` can help pay conspire.
pub fn can_conspire(s: &GameState, player: PlayerId, colors: &[Color], id: ObjectId) -> bool {
    s.object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.controller == player && !o.tapped)
        && s.characteristics_arc(id)
            .is_some_and(|c| c.is_creature() && c.colors.iter().any(|x| colors.contains(x)))
}

/// The conspire costs the payment declares for a spell `card` with these
/// abilities: two creatures for each instance paid (702.78b).
pub(crate) fn declared(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    abilities: &[Ability],
    payment: &Payment,
) -> Result<Vec<Vec<ObjectId>>, InvalidAction> {
    let named: Vec<Vec<ObjectId>> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Conspire(ids) => Some(ids.clone()),
            _ => None,
        })
        .collect();
    if named.is_empty() {
        return Ok(vec![]);
    }
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    let instances = abilities
        .iter()
        .filter(|a| matches!(a, Ability::Conspire))
        .count();
    if instances == 0 {
        return bad(crate::i18n::msg!("errors-no-conspire"));
    }
    if named.len() > instances {
        return bad(crate::i18n::msg!("errors-conspire-once"));
    }
    let colors = s
        .characteristics_arc(card)
        .map(|c| c.colors.clone())
        .unwrap_or_default();
    // A creature tapped for conspire pays for nothing else (convoke,
    // improvise, waterbend, teamwork, another conspire).
    crate::engine::tap_to_pay::check_distinct(payment)?;
    for pair in &named {
        if pair.len() != 2 || !pair.iter().all(|id| can_conspire(s, player, &colors, *id)) {
            return bad(crate::i18n::msg!("errors-conspire-creatures"));
        }
    }
    Ok(named)
}

/// Rule 601.2h: taps the creatures declared for conspire.
pub(crate) fn pay(s: &mut GameState, declared: &[Vec<ObjectId>]) {
    for id in declared.iter().flatten() {
        crate::engine::status::tap(s, *id);
    }
}

/// Rule 702.78a: the spell, cast with a conspire cost paid, has "when you cast
/// this spell, copy it"; 702.78b: one such ability for each instance paid.
pub(crate) fn became_cast(s: &mut GameState, spell: ObjectId, declared: &[Vec<ObjectId>]) {
    for _ in declared {
        let copy = Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::copy_spell(Objects::Triggering),
        )
        .with_text("Conspire");
        crate::engine::resolve::grant_until_end_of_turn(s, spell, copy);
    }
}
