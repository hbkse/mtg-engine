use crate::ids::BECOME_THE_PILOT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Become the Pilot: Enchant noncommander creature
// You control enchanted creature.
// Enchanted creature gets +2/+2 and can't be blocked unless it's attacking its owner or a permanent its owner controls.
pub fn card() -> CardDefinition {
    // Rule 508.1b: attacking that player or a planeswalker they control. A
    // battle being attacked is protected by, so not controlled by, the
    // defending player (310.9b, 310.12a).
    let not_attacking = |owner: ControllerFilter| {
        ObjectFilter::permanent()
            .owned_by(owner)
            .with(Predicate::Not(Box::new(Predicate::AttackingPlayer {
                player: owner,
                or_planeswalker: true,
            })))
    };
    CardDefinition::aura(
        BECOME_THE_PILOT,
        "Become the Pilot",
        "{3}{U}{U}",
        ObjectFilter::creature().with(Predicate::Not(Box::new(Predicate::Commander))),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached().any_of(vec![
            not_attacking(ControllerFilter::You),
            not_attacking(ControllerFilter::Opponent),
        ]),
        restriction: Restriction::CantBeBlocked,
    }))
}
