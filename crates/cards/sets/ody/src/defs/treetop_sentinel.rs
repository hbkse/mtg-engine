use crate::helpers::*;
use crate::ids::TREETOP_SENTINEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Treetop Sentinel: Flying, protection from green
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREETOP_SENTINEL,
        "Treetop Sentinel",
        "{2}{U}{U}",
        &["Bird", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(protection_from(Color::Green))
}
