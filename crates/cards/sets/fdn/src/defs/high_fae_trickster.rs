use crate::ids::HIGH_FAE_TRICKSTER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// High Fae Trickster: Flash. Flying. You may cast spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGH_FAE_TRICKSTER,
        "High Fae Trickster",
        "{3}{U}",
        &["Faerie", "Wizard"],
        4,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any),
    }))
}
