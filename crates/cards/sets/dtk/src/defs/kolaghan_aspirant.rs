use crate::ids::KOLAGHAN_ASPIRANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kolaghan Aspirant: Whenever this creature becomes blocked by a creature, this creature deals 1 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOLAGHAN_ASPIRANT, "Kolaghan Aspirant", "{1}{R}", &["Human", "Warrior"], 2, 1)
    .with_ability(
        Ability::triggered(
            // Rule 509.3d.
            Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: true, by: None },
            vec![],
            Effect::damage(1, That::Triggering),
        )
        .with_text("Whenever this creature becomes blocked by a creature, this creature deals 1 damage to that creature."),
    )
}
