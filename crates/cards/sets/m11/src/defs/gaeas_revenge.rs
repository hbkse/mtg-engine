use crate::ids::GAEAS_REVENGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color::Green;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gaea's Revenge: This spell can't be countered.
// Haste
// This creature can't be the target of nongreen spells or abilities from nongreen sources.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAEAS_REVENGE,
        "Gaea's Revenge",
        "{5}{G}{G}",
        &["Elemental"],
        8,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(ObjectFilter::spell().not_color(Green)),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).not_color(Green)),
    }))
}
