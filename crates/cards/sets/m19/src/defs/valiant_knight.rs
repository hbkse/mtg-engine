use crate::helpers::*;
use crate::ids::VALIANT_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Valiant Knight: Other Knights you control get +1/+1.
// {3}{W}{W}: Knights you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    let knights = || ObjectFilter::permanent().subtype("Knight").you_control();
    CardDefinition::creature(
        VALIANT_KNIGHT,
        "Valiant Knight",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        4,
    )
    .with_ability(Ability::anthem(knights().other(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{W}")],
            vec![],
            Effect::gain_keyword(Objects::Matching(knights()), DoubleStrike),
        )
        .with_text("{3}{W}{W}: Knights you control gain double strike until end of turn."),
    )
}
