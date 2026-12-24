use crate::helpers::*;
use crate::ids::RALLYING_ROAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rallying Roar: Creatures you control get +1/+1 until end of turn. Untap them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLYING_ROAR, "Rallying Roar", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(1, 1),
            Effect::Untap(Objects::Matching(creatures_you_control())),
        ]),
    )
}
