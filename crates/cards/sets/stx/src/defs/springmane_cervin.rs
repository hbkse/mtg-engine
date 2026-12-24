use crate::ids::SPRINGMANE_CERVIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Springmane Cervin: When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRINGMANE_CERVIN,
        "Springmane Cervin",
        "{2}{G}",
        &["Elk"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
