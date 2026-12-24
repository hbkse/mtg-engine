use crate::ids::UNNATURAL_ENDURANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unnatural Endurance: Devoid (This card has no color.)
// Target creature gets +2/+0 until end of turn. Regenerate it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNNATURAL_ENDURANCE, "Unnatural Endurance", "{B}")
        .devoid()
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::regenerate(Objects::Target(0)),
            ]),
        )
}
