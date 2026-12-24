use crate::ids::ACOLYTE_OF_THE_INFERNO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, That};
use mtg_engine_core::target::ObjectFilter;

// Acolyte of the Inferno: Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
// Whenever this creature becomes blocked by a creature, it deals 2 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACOLYTE_OF_THE_INFERNO,
        "Acolyte of the Inferno",
        "{2}{R}",
        &["Human", "Monk"],
        3,
        1,
    )
    .with_ability(Ability::renown(1))
    .with_ability(
        Ability::triggered(
            // Rule 509.3d.
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::damage(2, That::Triggering),
        )
        .with_text("Whenever this creature becomes blocked by a creature, it deals 2 damage to that creature."),
    )
}
