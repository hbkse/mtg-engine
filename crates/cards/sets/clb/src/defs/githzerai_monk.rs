use crate::helpers::*;
use crate::ids::GITHZERAI_MONK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Githzerai Monk: Flash
// Flying
// Psychic Defense — When this creature enters, tap all creatures you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GITHZERAI_MONK,
        "Githzerai Monk",
        "{4}{W}",
        &["Gith", "Monk"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Matching(opponents_creatures()))).with_text(
            "Psychic Defense — When this creature enters, tap all creatures you don't control.",
        ),
    )
}
