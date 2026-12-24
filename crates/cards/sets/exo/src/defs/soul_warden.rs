use crate::ids::SOUL_WARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Soul Warden: Whenever another creature enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_WARDEN,
        "Soul Warden",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature enters, you gain 1 life."),
    )
}
