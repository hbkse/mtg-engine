use crate::ids::SENATE_GRIFFIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Senate Griffin: Flying
// When this creature enters, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENATE_GRIFFIN,
        "Senate Griffin",
        "{2}{W/U}{W/U}",
        &["Griffin"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::scry(1)).with_text("When this creature enters, scry 1."),
    )
}
