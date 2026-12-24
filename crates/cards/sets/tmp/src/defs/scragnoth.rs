use crate::ids::SCRAGNOTH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Scragnoth: This spell can't be countered.
// Protection from blue
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRAGNOTH, "Scragnoth", "{4}{G}", &["Beast"], 3, 4)
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
        ))
}
