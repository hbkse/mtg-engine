use crate::ids::SANDSTORM_CHARGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Sandstorm Charger: Megamorph {4}{W}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTORM_CHARGER,
        "Sandstorm Charger",
        "{4}{W}",
        &["Beast"],
        3,
        4,
    )
    .with_ability(Ability::megamorph("{4}{W}"))
}
