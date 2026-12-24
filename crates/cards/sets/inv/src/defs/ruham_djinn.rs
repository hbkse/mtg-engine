use crate::helpers::*;
use crate::ids::RUHAM_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ruham Djinn: First strike
// This creature gets -2/-2 as long as white is the most common color among all permanents or is tied for most common.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUHAM_DJINN, "Ruham Djinn", "{5}{W}", &["Djinn"], 5, 5)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(Ability::as_long_as(
            most_common_color(Color::White),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ))
}
