use crate::helpers::*;
use crate::ids::BAZAAR_TRADEMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bazaar Trademage: Flying
// When this creature enters, draw two cards, then discard three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAZAAR_TRADEMAGE,
        "Bazaar Trademage",
        "{2}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::draw(2), discard(3)]))
            .with_text("When this creature enters, draw two cards, then discard three cards."),
    )
}
