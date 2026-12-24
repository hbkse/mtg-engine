use crate::helpers::*;
use crate::ids::RHET_TOMB_MYSTIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Rhet-Tomb Mystic: Flying
// Each creature card in your hand has cycling {1}{U}. ({1}{U}, Discard that card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHET_TOMB_MYSTIC,
        "Rhet-Tomb Mystic",
        "{1}{U}",
        &["Zombie", "Bird", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 702.29a: cycling functions from the hand.
    .with_ability(have(
        ObjectFilter::card_in_hand()
            .you_own()
            .with_type(CardType::Creature),
        Ability::cycling("{1}{U}"),
    ))
}
