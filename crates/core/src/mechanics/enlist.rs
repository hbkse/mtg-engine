//! Enlist (rule 702.154): `Keyword::Enlist`, a static ability and a
//! triggered ability (702.154a): "As this creature attacks, you may tap up
//! to one untapped creature you control that you didn't choose to attack
//! with and that either has haste or has been under your control
//! continuously since this turn began. When you do, this creature gets
//! +X/+0 until end of turn, where X is the tapped creature's power."
//!
//! - The static ability is an optional cost to attack (702.154b, 508.1g):
//!   the attacking player names it in the declaration
//!   (`GameAction::DeclareAttackers`' `enlist`, one `EnlistDeclaration` per
//!   instance paid), checked with the rest of the declaration ([`check`],
//!   through the extension point `mechanics::check_optional_attack_costs`)
//!   and paid with the total cost to attack (508.1h / 508.1j, [`pay`],
//!   through `mechanics::pay_optional_attack_costs`), before the creatures
//!   become attacking (508.1k). A client learns which creatures each
//!   attacker may enlist from `queries::attack_options`.
//! - Paying it is the attacker enlisting the tapped creature (702.154c,
//!   `GameEvent::Enlisted`: "whenever this creature enlists a creature").
//! - The triggered ability is linked to that cost (702.154b, 607.2h): it
//!   triggers as the cost is paid, once for each instance paid and only for
//!   that instance's cost (702.154d), so it's made for that payment rather
//!   than matched against events. It goes on the stack with the attack
//!   triggers (508.2b), queued after them: its controller may put them in
//!   any order (603.3b), and the engine, which doesn't ask (see
//!   `StackEntry::trigger_batch`), puts the bonus on top so it resolves
//!   first ("whenever this creature attacks, ... where X is its power").
//!   X is the tapped creature's power as the ability resolves, or as it
//!   last existed (608.2h).

use crate::ability::{Ability, Keyword, Trigger};
use crate::action::{AttackDeclaration, EnlistDeclaration};
use crate::effect::{Amount, Effect, Objects, Quantity};
use crate::engine::{status, triggers};
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{GameState, PendingTrigger};
use crate::target::{ObjectFilter, Target};

impl Ability {
    /// Enlist (rule 702.154a).
    pub fn enlist() -> Ability {
        Ability::Keyword(Keyword::Enlist)
    }
}

impl Trigger {
    /// "Whenever [filter] enlists a creature" (rule 702.154c): the attacker is
    /// `Objects::Triggering`, the enlisted creature
    /// `Objects::TriggeringOther`.
    pub fn enlists(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Enlisted).object(what))
    }
}

/// Rule 702.154d: how many instances of enlist `attacker` has.
pub fn instances(s: &GameState, attacker: ObjectId) -> usize {
    s.ability_list(attacker)
        .iter()
        .filter(|a| **a == Ability::Keyword(Keyword::Enlist))
        .count()
}

/// Rule 702.154a: whether `attacker` (controlled by `player`) could enlist
/// `creature`: an untapped creature `player` controls on the battlefield,
/// not `attacker` (702.154c) and not attacking, with haste or under their
/// control continuously since the turn began. Whether `player` also
/// chose it to attack is the declaration's business ([`check`]).
pub fn can_enlist(s: &GameState, player: PlayerId, attacker: ObjectId, creature: ObjectId) -> bool {
    creature != attacker
        && s.object(creature).is_some_and(|o| {
            o.is_on_battlefield() && o.controller == player && !o.tapped && o.attacking.is_none()
        })
        && s.is_creature(creature)
        // Rule 702.154a: "has haste or has been under your control
        // continuously since this turn began" (as for a {T} cost, 302.6).
        && status::can_tap_creature(s, creature)
}

/// Rules 508.1g / 702.154a-d: checks the enlist costs a declaration of
/// attackers chooses: each by a declared attacker, at most one for each of
/// its instances of enlist, each tapping a different creature that could be
/// enlisted and that wasn't chosen to attack.
pub(crate) fn check(
    s: &GameState,
    player: PlayerId,
    attackers: &[AttackDeclaration],
    enlist: &[EnlistDeclaration],
) -> Result<(), InvalidAction> {
    for (i, e) in enlist.iter().enumerate() {
        let illegal = |reason: crate::i18n::Message| InvalidAction::IllegalAttacker {
            object: e.attacker,
            reason,
        };
        if !attackers.iter().any(|d| d.attacker == e.attacker) {
            return Err(illegal(crate::i18n::msg!("errors-enlist-not-attacking")));
        }
        let paid = enlist[..=i]
            .iter()
            .filter(|o| o.attacker == e.attacker)
            .count();
        if paid > instances(s, e.attacker) {
            return Err(illegal(crate::i18n::msg!("errors-enlist-instances")));
        }
        if enlist[..i].iter().any(|o| o.creature == e.creature) {
            return Err(illegal(crate::i18n::msg!("errors-enlist-twice")));
        }
        if attackers.iter().any(|d| d.attacker == e.creature) {
            return Err(illegal(crate::i18n::msg!("errors-enlist-attacker")));
        }
        if !can_enlist(s, player, e.attacker, e.creature) {
            return Err(illegal(crate::i18n::msg!("errors-enlist-creature")));
        }
    }
    Ok(())
}

/// Rules 508.1j / 702.154a-c: pays the enlist costs: taps each enlisted
/// creature (the attacker enlists it, `GameEvent::Enlisted`), and, for
/// each, the linked "when you do" ability triggers (702.154b / d),
/// returned for the caller to queue. A creature that paying the rest of
/// the cost to attack tapped can't be tapped again: the declaration is
/// then illegal.
pub(crate) fn pay(
    s: &mut GameState,
    player: PlayerId,
    enlist: &[EnlistDeclaration],
) -> Result<Vec<PendingTrigger>, InvalidAction> {
    let mut linked = vec![];
    for e in enlist {
        if !status::tap(s, e.creature) {
            return Err(InvalidAction::IllegalAttacker {
                object: e.attacker,
                reason: crate::i18n::msg!("errors-enlist-tapped"),
            });
        }
        let attacker_name = s.name_of(e.attacker);
        s.log(msg!(
            "log-enlists",
            card = s.name_arg(e.attacker),
            enlisted = s.name_arg(e.creature)
        ));
        triggers::fire(
            s,
            GameEvent::Enlisted {
                player,
                attacker: e.attacker,
                enlisted: e.creature,
            },
        );
        linked.push(linked_trigger(player, e, attacker_name));
    }
    Ok(linked)
}

/// Rule 702.154a: "When you do, this creature gets +X/+0 until end of turn,
/// where X is the tapped creature's power" (its power read as the ability
/// resolves, or as it last existed, 608.2h).
fn linked_trigger(player: PlayerId, e: &EnlistDeclaration, source_name: String) -> PendingTrigger {
    PendingTrigger {
        source_found: None,
        target_chooser: None,
        source_transformations: None,
        controller: player,
        doubled_by: vec![],
        source: e.attacker,
        source_name,
        targets: vec![],
        effect: Effect::Pump {
            what: Objects::This,
            power: Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::Power,
            },
            toughness: Amount::Fixed(0),
        },
        triggering: Some(Target::Object(e.creature)),
        triggering_player: None,
        triggering_related: None,
        triggering_targets: None,
        event_amount: 0,
        event_excess: 0,
        event_mana: vec![],
        votes: vec![],
        event_counters: vec![],
        preset_targets: vec![],
        outer_roles: Default::default(),
        ability_index: None,
        ability_identity: None,
        created_by: None,
        text: Some(
            "Enlist (When you do, this creature gets +X/+0 until end of turn, where X is the tapped creature's power.)"
                .into(),
        ),
        modes: vec![],
        modes_once: false,
        modes_choose: 0,
        modes_up_to: false,
        modes_min: 0,
        modes_once_each_turn: false,
        modes_at_random: false,
        modes_choose_amount: None,
        modes_chosen: vec![],
        batch: None,
        x: 0,
        group: None,
        group_objects: vec![],
        ability_id: None,
        backup: false,
        granted_by: None,
    }
}
