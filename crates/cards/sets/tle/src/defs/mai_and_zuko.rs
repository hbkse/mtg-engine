use crate::helpers::*;
use crate::ids::MAI_AND_ZUKO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mai and Zuko: Firebending 3
// You may cast Ally spells and artifact spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAI_AND_ZUKO,
        "Mai and Zuko",
        "{1}{U}{B}{R}",
        &["Human", "Noble", "Ally"],
        3,
        5,
    )
    .legendary()
    .with_ability(Ability::firebending(3))
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::in_zone(FilterZone::Any).subtype("Ally"),
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
        ]),
    }))
}
