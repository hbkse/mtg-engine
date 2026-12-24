use crate::helpers::*;
use crate::ids::FILTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Filth: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// As long as this card is in your graveyard and you control a Swamp, creatures you control have swampwalk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FILTH, "Filth", "{3}{B}", &["Incarnation"], 2, 2)
        .with_keywords(&[Keyword::Swampwalk])
        .with_ability(incarnation("Swamp", Keyword::Swampwalk))
}
