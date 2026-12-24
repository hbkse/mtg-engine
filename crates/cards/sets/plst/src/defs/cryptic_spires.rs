use crate::ids::CRYPTIC_SPIRES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cryptic Spires: As you create your deck, circle two of the colors below.
// This land enters tapped.
// {T}: Add one mana of either of the circled colors.
pub fn card() -> CardDefinition {
    // Rule 207.5: the deck says which colors are circled on each copy
    // (`registry::listed_card`).
    CardDefinition::land(CRYPTIC_SPIRES, "Cryptic Spires")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::CircledColors),
        ))
}
