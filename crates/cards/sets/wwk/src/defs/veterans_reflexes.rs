use crate::ids::VETERANS_REFLEXES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Veteran's Reflexes: Target creature gets +1/+1 until end of turn. Untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VETERANS_REFLEXES, "Veteran's Reflexes", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
