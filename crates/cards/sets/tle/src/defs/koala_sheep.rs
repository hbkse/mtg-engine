use crate::ids::KOALA_SHEEP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Koala-Sheep: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOALA_SHEEP,
        "Koala-Sheep",
        "{2}{W}",
        &["Bear", "Sheep"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
