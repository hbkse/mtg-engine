use crate::ids::SOARING_SANDWING;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Soaring Sandwing: Flying
// When this creature enters, you gain 3 life.
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOARING_SANDWING,
        "Soaring Sandwing",
        "{4}{W}{W}",
        &["Dinosaur"],
        3,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_ability(Ability::typecycling("Plains", "{2}"))
}
