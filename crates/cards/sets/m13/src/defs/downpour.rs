use crate::ids::DOWNPOUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Downpour: Tap up to three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOWNPOUR, "Downpour", "{1}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::Tap(Objects::EachTarget),
    )
}
