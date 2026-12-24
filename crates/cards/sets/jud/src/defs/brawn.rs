use crate::helpers::*;
use crate::ids::BRAWN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Brawn: Trample
// As long as this card is in your graveyard and you control a Forest, creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAWN, "Brawn", "{3}{G}", &["Incarnation"], 3, 3)
        .with_keywords(&[Keyword::Trample])
        .with_ability(incarnation("Forest", Keyword::Trample))
}
