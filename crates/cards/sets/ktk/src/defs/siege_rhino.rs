use crate::helpers::*;
use crate::ids::SIEGE_RHINO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Siege Rhino: Trample
// When this creature enters, each opponent loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIEGE_RHINO, "Siege Rhino", "{1}{W}{B}{G}", &["Rhino"], 4, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::when_enters(drain(3)).with_text(
            "When this creature enters, each opponent loses 3 life and you gain 3 life.",
        ))
}
