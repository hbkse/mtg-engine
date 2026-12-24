use crate::helpers::*;
use crate::ids::SULAM_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sulam Djinn: Trample
// This creature gets -2/-2 as long as green is the most common color among all permanents or is tied for most common.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SULAM_DJINN, "Sulam Djinn", "{5}{G}", &["Djinn"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::as_long_as(
            most_common_color(Color::Green),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ))
}
