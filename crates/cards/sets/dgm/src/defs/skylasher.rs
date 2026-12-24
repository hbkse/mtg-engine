use crate::ids::SKYLASHER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Skylasher: Flash
// This spell can't be countered.
// Reach, protection from blue
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYLASHER, "Skylasher", "{1}{G}", &["Insect"], 2, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
        ))
}
