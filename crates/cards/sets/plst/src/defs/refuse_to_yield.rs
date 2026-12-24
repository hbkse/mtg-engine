use crate::ids::REFUSE_TO_YIELD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Refuse to Yield: Target creature gets +2/+7 until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REFUSE_TO_YIELD, "Refuse to Yield", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 7),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
