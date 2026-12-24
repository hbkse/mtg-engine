use crate::helpers::*;
use crate::ids::BEDLAM_REVELER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Bedlam Reveler: This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, discard your hand, then draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEDLAM_REVELER,
        "Bedlam Reveler",
        "{6}{R}{R}",
        &["Devil", "Horror"],
        3,
        4,
    )
    // Rule 118.7a.
    .with_ability(Ability::CostsLessBy(count(
        instant_or_sorcery_in_your_graveyard(),
    )))
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
            Effect::draw(3),
        ]))
        .with_text("When this creature enters, discard your hand, then draw three cards."),
    )
}
