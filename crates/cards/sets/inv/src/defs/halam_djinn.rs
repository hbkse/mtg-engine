use crate::helpers::*;
use crate::ids::HALAM_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Halam Djinn: Haste
// This creature gets -2/-2 as long as red is the most common color among all permanents or is tied for most common.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALAM_DJINN, "Halam Djinn", "{5}{R}", &["Djinn"], 6, 5)
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::as_long_as(
            most_common_color(Color::Red),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ))
}
