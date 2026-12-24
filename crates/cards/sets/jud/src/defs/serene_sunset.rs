use crate::ids::SERENE_SUNSET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Serene Sunset: Prevent all combat damage X target creatures would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SERENE_SUNSET, "Serene Sunset", "{X}{G}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::ForEachObject {
            what: Objects::EachTarget,
            effect: Box::new(DamageShield::dealt_by(Objects::Affected).combat().effect()),
        },
    )
}
