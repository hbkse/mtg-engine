use crate::ids::ORNAMENTAL_COURAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ornamental Courage: Untap target creature. It gets +1/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORNAMENTAL_COURAGE, "Ornamental Courage", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 1, 3),
        ]),
    )
}
