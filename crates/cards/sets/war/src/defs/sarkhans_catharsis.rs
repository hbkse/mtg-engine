use crate::ids::SARKHANS_CATHARSIS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sarkhan's Catharsis: Sarkhan's Catharsis deals 5 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SARKHANS_CATHARSIS, "Sarkhan's Catharsis", "{4}{R}").spell(
        vec![TargetSpec::with_filter(TargetFilter::PlayerOrPlaneswalker)],
        Effect::damage(5, 0),
    )
}
