use crate::ids::GALVANIZING_SAWSHIP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Galvanizing Sawship: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 3+.)
// 3+ | Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GALVANIZING_SAWSHIP, "Galvanizing Sawship", "{5}{R}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(6, 5)
        .with_ability(Ability::station())
        .station_symbol(
            3,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Haste),
            ],
            true,
        )
}
