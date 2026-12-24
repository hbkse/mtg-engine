use crate::ids::MIDNIGHT_GUARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Midnight Guard: Whenever another creature enters, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIDNIGHT_GUARD,
        "Midnight Guard",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever another creature enters, untap this creature."),
    )
}
