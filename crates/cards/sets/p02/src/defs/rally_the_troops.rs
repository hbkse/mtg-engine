use crate::helpers::*;
use crate::ids::RALLY_THE_TROOPS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rally the Troops: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Untap all creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_THE_TROOPS, "Rally the Troops", "{W}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![],
            Effect::Untap(Objects::Matching(creatures_you_control())),
        )
}
