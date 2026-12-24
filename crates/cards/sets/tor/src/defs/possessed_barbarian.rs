use crate::helpers::*;
use crate::ids::POSSESSED_BARBARIAN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Possessed Barbarian: First strike
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1, is black, and has "{2}{B}, {T}: Destroy target red creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POSSESSED_BARBARIAN,
        "Possessed Barbarian",
        "{2}{R}{R}",
        &["Human", "Barbarian", "Horror"],
        3,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_becomes(
        Color::Black,
        vec![possessed_destroys(Color::Red, "red")],
    ))
}
