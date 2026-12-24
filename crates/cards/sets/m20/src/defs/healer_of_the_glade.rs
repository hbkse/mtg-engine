use crate::ids::HEALER_OF_THE_GLADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Healer of the Glade: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEALER_OF_THE_GLADE,
        "Healer of the Glade",
        "{G}",
        &["Elemental"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
