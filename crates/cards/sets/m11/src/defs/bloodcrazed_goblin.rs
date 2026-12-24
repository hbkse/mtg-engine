use crate::ids::BLOODCRAZED_GOBLIN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Bloodcrazed Goblin: This creature can't attack unless an opponent has been dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODCRAZED_GOBLIN,
        "Bloodcrazed Goblin",
        "{R}",
        &["Goblin", "Berserker"],
        2,
        2,
    )
    // Rule 508.1c: "can't attack unless ..." is a restriction while the
    // condition doesn't hold.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::happened_this_turn(
            EventFilter::player_dealt_damage(Who::Opponent, None),
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
