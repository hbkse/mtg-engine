use crate::ids::MARSHMIST_TITAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Marshmist Titan: This spell costs {X} less to cast, where X is your devotion to black.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARSHMIST_TITAN,
        "Marshmist Titan",
        "{6}{B}",
        &["Giant"],
        4,
        5,
    )
    .with_ability(Ability::CostsLessBy(Amount::Devotion(vec![Color::Black])))
}
