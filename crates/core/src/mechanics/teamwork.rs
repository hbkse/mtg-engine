//! Teamwork (rule 702.194): an optional additional cost of a spell,
//! tapping creatures with enough total power.
//!
//! Rule 702.194a: "Teamwork N" means "As an additional cost to cast this
//! spell, you may tap any number of creatures you control with total power
//! N or more", paid like any additional cost (601.2b, 601.2f-h). The
//! creatures are named in the payment (`AdditionalCost::Teamwork`), which
//! declares the intention to pay it, and checked and tapped through the
//! extension points `mechanics::declared_costs` / `pay_declared_costs`
//! (crew's power total, 702.122a, with the tap-to-pay machinery's check that
//! each permanent pays for one thing only). They become tapped "to pay a
//! teamwork cost" (`GameEvent::Tapped::paid_for`). Rule 702.194b: the
//! spell is then "cast using teamwork" (`CostsPaid::teamwork`,
//! `Condition::CastUsingTeamwork`), which may choose more modes
//! (`SpellAbility::choose_more_if`); 702.194c: targets of a part that
//! applies only with teamwork are chosen only then (`TargetSpec::teamwork`,
//! filtered where the kicker's are, 601.2c).

use crate::ability::{Ability, TapCost, Trigger};
use crate::action::{AdditionalCost, Payment};
use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// Teamwork N (rule 702.194a).
    pub fn teamwork(n: u32) -> Ability {
        Ability::Teamwork(n)
    }
}

impl CardDefinition {
    /// After `modal`: "Choose one. If this spell was cast using teamwork,
    /// choose [n] instead" (rules 700.2d, 702.194b): the general "choose N
    /// if [condition]" (`SpellAbility::choose_more_if`) with
    /// `Condition::CastUsingTeamwork`, judged with the teamwork cost the
    /// caster declares (601.2b).
    pub fn choosing_with_teamwork(mut self, n: u32) -> Self {
        if let Some(Ability::Spell(spell)) = self.abilities.last_mut() {
            spell.choose_more_if = Some((crate::effect::Condition::CastUsingTeamwork, n));
        }
        self
    }
}

impl Trigger {
    /// "Whenever [filter] becomes tapped to pay a teamwork cost" (rule
    /// 702.194a); the permanent is the extra object.
    pub fn tapped_for_teamwork(what: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Tapped)
                .object(what)
                .with(EventPredicate::TappedToPay(vec![TapCost::Teamwork])),
        )
    }
}

/// Rule 702.194a: the N of teamwork N, for a spell with these abilities that
/// has it.
pub(crate) fn power_needed(abilities: &[Ability]) -> Option<u32> {
    let of = |a: &Ability| match a {
        Ability::Teamwork(n) => Some(*n),
        _ => None,
    };
    abilities.iter().filter_map(of).max()
}

/// The teamwork cost the payment declares for a spell with these
/// abilities (610.5: granted ones included): the creatures to tap, or
/// `None` when it isn't declared.
pub(crate) fn declared(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    payment: &Payment,
) -> Result<Option<Vec<ObjectId>>, InvalidAction> {
    let named: Vec<&Vec<ObjectId>> = payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Teamwork(ids) => Some(ids),
            _ => None,
        })
        .collect();
    let bad = |reason: crate::i18n::Message| Err(InvalidAction::CannotPayCost { reason });
    let creatures = match named.as_slice() {
        [] => return Ok(None),
        [one] => (*one).clone(),
        _ => return bad(crate::i18n::msg!("errors-teamwork-once")),
    };
    let Some(n) = power_needed(abilities) else {
        return bad(crate::i18n::msg!("errors-no-teamwork"));
    };
    crate::engine::tap_to_pay::check_distinct(payment)?;
    let _layers = s.layer_session();
    let mut total = 0;
    for id in &creatures {
        if !crate::engine::tap_to_pay::can_tap(
            s,
            player,
            *id,
            crate::engine::tap_to_pay::Tappable::Creature,
        ) {
            return bad(crate::i18n::msg!(
                "errors-teamwork-creature",
                object = id.to_string()
            ));
        }
        total += crate::mechanics::crew::counts_for(s, *id, TapCost::Teamwork);
    }
    // Rule 702.194a: total power N or more.
    if total < n as i32 {
        return bad(crate::i18n::msg!("errors-teamwork-power", n = n));
    }
    Ok(Some(creatures))
}

/// Rule 601.2h: taps the creatures declared for teamwork, "to pay a
/// teamwork cost".
pub(crate) fn pay(s: &mut GameState, declared: &Option<Vec<ObjectId>>) {
    for id in declared.iter().flatten() {
        crate::engine::status::tap_for(s, *id, Some(TapCost::Teamwork), None);
    }
}

/// Rule 702.194b: `spell` was cast using teamwork.
pub(crate) fn became_cast(s: &mut GameState, spell: ObjectId, declared: &Option<Vec<ObjectId>>) {
    if declared.is_some()
        && let Some(obj) = s.object_mut(spell)
    {
        obj.costs_paid.teamwork = true;
    }
}

/// Whether the payment declares the teamwork cost (checked by `declared`).
pub(crate) fn declares(payment: &Payment) -> bool {
    payment
        .additional
        .iter()
        .any(|c| matches!(c, AdditionalCost::Teamwork(_)))
}
