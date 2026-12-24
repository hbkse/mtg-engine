//! Prowl (rule 702.76): a static ability that functions on the stack,
//! "You may pay [cost] rather than pay this spell's mana cost if a player
//! was dealt combat damage this turn by a source that, at the time it dealt
//! that damage, was under your control and had any of this spell's
//! creature types" (702.76a).
//!
//! How it's built, like spectacle: the card's printed alternative cost
//! (`Ability::AlternativeCost`, chosen with `AlternativeCost::Printed`;
//! 118.9, paid by 601.2b and 601.2f-h) with a `Condition::Happened` over
//! this turn's combat `DamageDealt` events whose source was under your
//! control then (`EventPredicate::SourceControlledThen`, the event's
//! `source_controller`) and shared a creature type with this spell as it
//! dealt the damage (`EventPredicate::Source` judges damage's source by
//! the event's `source_as_dealt` record looking back, 603.10; a changeling
//! has every creature type, 702.73a). "If its prowl cost was paid"
//! (702.76a) is `Condition::prowl_cost_paid()`, read on the permanent the
//! spell became (400.7d).

use crate::ability::{Ability, Who};
use crate::action::AlternativeCost;
use crate::effect::Condition;
use crate::event::{EventFilter, EventPredicate};
use crate::mana::ManaCost;
use crate::target::{FilterZone, ObjectFilter, SharedQuality};

impl Ability {
    /// "Prowl [cost]" (rule 702.76a).
    pub fn prowl(cost: &str) -> Ability {
        Ability::AlternativeCost {
            cost: ManaCost::parse(cost).expect("bad prowl cost"),
            condition: Some(Condition::prowl()),
            additional: vec![],
            spend_only_mana_from: None,
        }
    }
}

impl Condition {
    /// Rule 702.76a: "a player was dealt combat damage this turn by a
    /// source that, at the time it dealt that damage, was under your
    /// control and had any of this spell's creature types".
    pub fn prowl() -> Condition {
        let this = ObjectFilter::in_zone(FilterZone::Any).this();
        Condition::happened_this_turn(
            EventFilter::player_dealt_damage(Who::Any, Some(true))
                .with(EventPredicate::SourceControlledThen(Who::You))
                .source(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .shares(SharedQuality::CreatureType, this),
                ),
        )
    }

    /// "If its prowl cost was paid" (rule 702.76a): the spell (or the
    /// permanent it became, 400.7d) was cast for its printed alternative
    /// cost, which on a card with prowl is its prowl cost.
    pub fn prowl_cost_paid() -> Condition {
        Condition::AlternativeCostPaid(AlternativeCost::Printed)
    }
}
