use crate::helpers::*;
use crate::ids::SERPENT_OF_THE_PASS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Serpent of the Pass: If there are three or more Lesson cards in your graveyard, you may cast this spell as though it had flash.
// This spell costs {1} less to cast for each noncreature, nonland card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERPENT_OF_THE_PASS,
        "Serpent of the Pass",
        "{5}{U}{U}",
        &["Serpent"],
        6,
        5,
    )
    .with_ability(Ability::FlashIf(lessons(3)))
    .with_ability(Ability::CostsLessBy(count(
        ObjectFilter::card_in_graveyard()
            .you_own()
            .not_type(Creature)
            .not_type(Land),
    )))
}
