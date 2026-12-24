use crate::ids::ESSENCE_WARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Essence Warden: Whenever another creature enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESSENCE_WARDEN,
        "Essence Warden",
        "{G}",
        &["Elf", "Shaman"],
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
