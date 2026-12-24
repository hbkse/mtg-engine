use crate::ids::BROTHERHOOD_AMBUSHERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Brotherhood Ambushers: Freerunning {3}{B} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROTHERHOOD_AMBUSHERS,
        "Brotherhood Ambushers",
        "{4}{B}",
        &["Human", "Assassin"],
        6,
        3,
    )
    .with_ability(Ability::freerunning("{3}{B}"))
}
