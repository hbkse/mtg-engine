use crate::ids::GERRARDS_COMMAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gerrard's Command: Untap target creature. It gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GERRARDS_COMMAND, "Gerrard's Command", "{G}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 3, 3),
        ]),
    )
}
