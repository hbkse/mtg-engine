use crate::helpers::*;
use crate::ids::ANGER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Anger: Haste
// As long as this card is in your graveyard and you control a Mountain, creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGER, "Anger", "{3}{R}", &["Incarnation"], 2, 2)
        .with_keywords(&[Keyword::Haste])
        .with_ability(incarnation("Mountain", Keyword::Haste))
}
