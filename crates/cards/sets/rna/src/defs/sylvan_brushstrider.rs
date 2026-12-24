use crate::ids::SYLVAN_BRUSHSTRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sylvan Brushstrider: When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVAN_BRUSHSTRIDER,
        "Sylvan Brushstrider",
        "{2}{G}",
        &["Beast"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
