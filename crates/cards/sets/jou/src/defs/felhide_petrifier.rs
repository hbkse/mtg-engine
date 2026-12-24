use crate::helpers::*;
use crate::ids::FELHIDE_PETRIFIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Felhide Petrifier: Deathtouch
// Other Minotaur creatures you control have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELHIDE_PETRIFIER,
        "Felhide Petrifier",
        "{2}{B}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Minotaur").other(),
        Keyword::Deathtouch,
    ))
}
