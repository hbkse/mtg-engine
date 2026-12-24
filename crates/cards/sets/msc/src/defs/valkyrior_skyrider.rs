use crate::ids::VALKYRIOR_SKYRIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Valkyrior Skyrider: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALKYRIOR_SKYRIDER,
        "Valkyrior Skyrider",
        "{4}{W}",
        &["God", "Warrior", "Hero"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
