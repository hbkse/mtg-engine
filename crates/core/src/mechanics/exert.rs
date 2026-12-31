//! Exert (rule 701.43).
//!
//! - As a cost: "Exert [this permanent]" is `Cost::ExertThis`, paid by
//!   `engine::costs` through [`exert`].
//! - As it attacks (701.43d): "You may exert this creature as it attacks"
//!   is `StaticAbility::MayExertAsItAttacks` (`Ability::exert_as_it_attacks`),
//!   an optional cost to attack (508.1g): the attacking player names the
//!   attackers they exert in the declaration (`GameAction::DeclareAttackers`'
//!   `exert`), checked with the rest of the declaration ([`check`], through
//!   the extension point `mechanics::check_optional_attack_costs`) and paid
//!   with the total cost to attack ([`pay`], through
//!   `mechanics::pay_optional_attack_costs`). A client learns which
//!   attackers may be exerted from `queries::attack_options`.
//! - The linked "when you do" ability (701.43d, 607.2h) triggers on that
//!   exert: `Trigger::exerted_as_it_attacks` (the event's
//!   `as_it_attacks`). It's put on the stack with the attack triggers.
//! - Every exert fires `GameEvent::Exerted` ("whenever you exert a
//!   creature", `Trigger::exerts`; "hasn't been exerted this turn").
//!
//! Rule 701.43a: an exerted permanent won't untap during the next untap step
//! of the player who exerted it, whoever controls it then (a "doesn't untap" restriction through that step,
//! `ForAsLongAs::ThroughNextUntapStep`); 701.43b: it can be exerted while
//! untapped (a creature with vigilance) or already exerted, and exerting
//! it again ends at the same untap step; 701.43c: only a permanent can be
//! exerted (`engine::costs`). As a cost, it happens even if the
//! ability is countered.

use crate::ability::{Ability, StaticAbility, Trigger, Who};
use crate::action::AttackDeclaration;
use crate::effect::{Condition, Effect, Objects, PlayerRef};
use crate::engine::resolve::execute;
use crate::engine::triggers;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, EventPredicate, GameEvent};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{GameState, ResolutionContext};
use crate::target::ObjectFilter;

impl Ability {
    /// "You may exert this creature as it attacks" (rule 701.43d).
    pub fn exert_as_it_attacks() -> Ability {
        Ability::Static(StaticAbility::MayExertAsItAttacks)
    }

    /// "If this creature hasn't been exerted this turn, you may exert it as
    /// it attacks" (rules 701.43d, 611.3a): exerted any way this turn (as
    /// this object, 400.7), it can't be.
    pub fn exert_as_it_attacks_if_not_exerted_this_turn() -> Ability {
        Ability::Static(StaticAbility::Conditional {
            condition: Condition::Not(Box::new(Condition::happened_this_turn(
                EventFilter::new(EventKind::Exerted).object(ObjectFilter::attached_self()),
            ))),
            ability: Box::new(StaticAbility::MayExertAsItAttacks),
        })
    }
}

impl Trigger {
    /// "When you do" after "you may exert this creature as it attacks"
    /// (rules 701.43d, 607.2h): this creature was exerted as it attacked.
    /// Rides along: the creature.
    pub fn exerted_as_it_attacks() -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Exerted)
                .object(ObjectFilter::attached_self())
                .with(EventPredicate::ExertedAsItAttacks),
        )
    }

    /// "Whenever [who] exert(s) a creature" (rule 701.43a), as a cost or as
    /// it attacks. Rides along: the exerted creature.
    pub fn exerts(who: Who) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Exerted)
                .by(who)
                .object(ObjectFilter::creature()),
        )
    }
}

/// Rule 701.43a: `player` exerts `permanent` (as it attacks, 701.43d, or
/// to pay a cost).
fn exert_as(s: &mut GameState, player: PlayerId, permanent: ObjectId, as_it_attacks: bool) {
    s.log(msg!("log-exerted", card = s.name_arg(permanent)));
    let ctx = ResolutionContext::new(player, permanent);
    execute(
        s,
        &Effect::doesnt_untap_during_next_untap_step(Objects::This, Some(PlayerRef::Controller)),
        &ctx,
    );
    triggers::fire(
        s,
        GameEvent::Exerted {
            player,
            permanent,
            as_it_attacks,
        },
    );
}

/// Rule 701.43a: `player` exerts `permanent` to pay a cost.
pub(crate) fn exert(s: &mut GameState, player: PlayerId, permanent: ObjectId) {
    exert_as(s, player, permanent, false);
}

/// Rule 701.43d: whether `attacker` may be exerted as it attacks now (it
/// has the static ability, its condition holding).
pub fn may_exert_as_it_attacks(s: &GameState, attacker: ObjectId) -> bool {
    s.object(attacker).is_some_and(|o| {
        s.active_statics(o)
            .iter()
            .any(|st| matches!(st, StaticAbility::MayExertAsItAttacks))
    })
}

/// Rules 508.1g / 701.43d: checks the attackers a declaration exerts: each
/// a declared attacker that may be exerted as it attacks, named once.
pub(crate) fn check(
    s: &GameState,
    attackers: &[AttackDeclaration],
    exert: &[ObjectId],
) -> Result<(), InvalidAction> {
    for (i, id) in exert.iter().enumerate() {
        let illegal = |reason: crate::i18n::Message| InvalidAction::IllegalAttacker {
            object: *id,
            reason,
        };
        if !attackers.iter().any(|d| d.attacker == *id) {
            return Err(illegal(msg!("errors-exert-not-attacking")));
        }
        if exert[..i].contains(id) {
            return Err(illegal(msg!("errors-exert-twice")));
        }
        if !may_exert_as_it_attacks(s, *id) {
            return Err(illegal(msg!("errors-exert-cant")));
        }
    }
    Ok(())
}

/// Rules 508.1j / 701.43d: pays the exert costs: each named attacker is
/// exerted (its linked "when you do" triggers on the event).
pub(crate) fn pay(s: &mut GameState, player: PlayerId, exert: &[ObjectId]) {
    for id in exert {
        // Rule 701.43c: only a permanent: not one sacrificed for the mana of
        // another cost to attack.
        if s.object(*id).is_some() {
            exert_as(s, player, *id, true);
        }
    }
}
