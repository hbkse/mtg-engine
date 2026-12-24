use crate::ids::DISSIPATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dissipate: Counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISSIPATE, "Dissipate", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::Counter {
            target: Objects::Target(0),
            exile_instead: Some(ObjectFilter::spell()),
        },
    )
}
