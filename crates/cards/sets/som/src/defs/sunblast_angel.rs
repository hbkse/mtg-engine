use crate::ids::SUNBLAST_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sunblast Angel: Flying
// When this creature enters, destroy all tapped creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNBLAST_ANGEL,
        "Sunblast Angel",
        "{4}{W}{W}",
        &["Angel"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().tapped(true),
        )))
        .with_text("When this creature enters, destroy all tapped creatures."),
    )
}
