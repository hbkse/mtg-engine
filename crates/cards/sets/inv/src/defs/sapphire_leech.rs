use crate::helpers::*;
use crate::ids::SAPPHIRE_LEECH;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sapphire Leech: Flying
// Blue spells you cast cost {U} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAPPHIRE_LEECH, "Sapphire Leech", "{1}{U}", &["Leech"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::CostIncreaseMana {
            spells: ObjectFilter::spell().color(Color::Blue).you_control(),
            mana: cost("{U}"),
        }))
}
