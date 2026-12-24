use crate::helpers::*;
use crate::ids::SPELLBANE_CENTAUR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spellbane Centaur: Creatures you control can't be the targets of blue spells or abilities from blue sources.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLBANE_CENTAUR,
        "Spellbane Centaur",
        "{2}{G}",
        &["Centaur"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: creatures_you_control(),
        spells: Some(ObjectFilter::spell().color(Color::Blue)),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue)),
    }))
}
