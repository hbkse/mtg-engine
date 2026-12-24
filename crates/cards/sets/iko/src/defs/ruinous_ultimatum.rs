use crate::helpers::*;
use crate::ids::RUINOUS_ULTIMATUM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ruinous Ultimatum: Destroy all nonland permanents your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        RUINOUS_ULTIMATUM,
        "Ruinous Ultimatum",
        "{R}{R}{W}{W}{W}{B}{B}",
    )
    .spell(
        vec![],
        Effect::Destroy(Objects::Matching(nonland_permanent().opponent_controls())),
    )
}
