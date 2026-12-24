use crate::ids::TUNNEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tunnel: Destroy target Wall. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TUNNEL, "Tunnel", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Wall"),
        )],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
