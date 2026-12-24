use crate::helpers::*;
use crate::ids::ZANAM_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Zanam Djinn: Flying
// This creature gets -2/-2 as long as blue is the most common color among all permanents or is tied for most common.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZANAM_DJINN, "Zanam Djinn", "{5}{U}", &["Djinn"], 5, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::as_long_as(
            most_common_color(Color::Blue),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ))
}
