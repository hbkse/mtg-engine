use crate::helpers::*;
use crate::ids::THORINS_LAST_STAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thorin's Last Stand: Choose one —
// • Creatures you control get +2/+1 until end of turn.
// • Destroy target artifact or enchantment. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THORINS_LAST_STAND, "Thorin's Last Stand", "{2}{W}{W}").modal(vec![
        (vec![], pump_team(2, 1)),
        (
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::gain_life(2),
            ]),
        ),
    ])
}
