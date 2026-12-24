use crate::ids::VIASHINO_OUTRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Viashino Outrider: Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_OUTRIDER,
        "Viashino Outrider",
        "{2}{R}",
        &["Lizard"],
        4,
        3,
    )
    .with_ability(Ability::echo("{2}{R}"))
}
