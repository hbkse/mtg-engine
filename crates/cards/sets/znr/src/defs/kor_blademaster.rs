use crate::helpers::*;
use crate::ids::KOR_BLADEMASTER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Kor Blademaster: Double strike
// Equipped Warriors you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_BLADEMASTER,
        "Kor Blademaster",
        "{1}{W}",
        &["Kor", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Warrior").equipped(true),
        ability: Box::new(Ability::Keyword(DoubleStrike)),
    }))
}
