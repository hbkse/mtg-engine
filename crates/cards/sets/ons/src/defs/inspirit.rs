use crate::ids::INSPIRIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Inspirit: Untap target creature. It gets +2/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSPIRIT, "Inspirit", "{2}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 2, 4),
        ]),
    )
}
