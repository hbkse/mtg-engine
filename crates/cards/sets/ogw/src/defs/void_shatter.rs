use crate::ids::VOID_SHATTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Void Shatter: Devoid (This card has no color.)
// Counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOID_SHATTER, "Void Shatter", "{1}{U}{U}")
        .devoid()
        .spell(
            vec![TargetSpec::spell()],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            },
        )
}
