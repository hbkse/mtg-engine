use crate::helpers::*;
use crate::ids::WINDGRACES_JUDGMENT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Windgrace's Judgment: For any number of opponents, destroy target nonland permanent that player controls.
pub fn card() -> CardDefinition {
    // With one opponent, "any number of opponents" is that opponent or none.
    CardDefinition::instant(WINDGRACES_JUDGMENT, "Windgrace's Judgment", "{3}{B}{G}").spell(
        vec![TargetSpec::object(nonland_permanent().opponent_controls()).optional()],
        Effect::Destroy(Objects::Target(0)),
    )
}
