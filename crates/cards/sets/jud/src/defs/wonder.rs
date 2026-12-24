use crate::helpers::*;
use crate::ids::WONDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wonder: Flying
// As long as this card is in your graveyard and you control an Island, creatures you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WONDER, "Wonder", "{3}{U}", &["Incarnation"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(incarnation("Island", Keyword::Flying))
}
