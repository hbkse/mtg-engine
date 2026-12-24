use crate::ids::FLAMECORE_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Flamecore Elemental: Echo {2}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMECORE_ELEMENTAL,
        "Flamecore Elemental",
        "{2}{R}{R}",
        &["Elemental"],
        5,
        4,
    )
    .with_ability(Ability::echo("{2}{R}{R}"))
}
