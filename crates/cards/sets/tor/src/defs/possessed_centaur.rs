use crate::helpers::*;
use crate::ids::POSSESSED_CENTAUR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Possessed Centaur: Trample
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1, is black, and has "{2}{B}, {T}: Destroy target green creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POSSESSED_CENTAUR,
        "Possessed Centaur",
        "{2}{G}{G}",
        &["Centaur", "Horror"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_becomes(
        Color::Black,
        vec![possessed_destroys(Color::Green, "green")],
    ))
}
