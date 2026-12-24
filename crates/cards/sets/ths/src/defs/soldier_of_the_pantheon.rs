use crate::ids::SOLDIER_OF_THE_PANTHEON;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Soldier of the Pantheon: Protection from multicolored
// Whenever an opponent casts a multicolored spell, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLDIER_OF_THE_PANTHEON,
        "Soldier of the Pantheon",
        "{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).multicolored(),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().multicolored()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever an opponent casts a multicolored spell, you gain 1 life."),
    )
}
