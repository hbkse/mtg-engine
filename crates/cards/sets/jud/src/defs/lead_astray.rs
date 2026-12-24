use crate::ids::LEAD_ASTRAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lead Astray: Tap up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEAD_ASTRAY, "Lead Astray", "{1}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::Tap(Objects::EachTarget),
    )
}
