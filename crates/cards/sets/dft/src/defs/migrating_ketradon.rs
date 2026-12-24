use crate::ids::MIGRATING_KETRADON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Migrating Ketradon: Reach
// When this creature enters, you gain 4 life.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIGRATING_KETRADON,
        "Migrating Ketradon",
        "{4}{G}{G}",
        &["Dinosaur"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
    .with_ability(Ability::cycling("{2}"))
}
