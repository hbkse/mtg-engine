use crate::ids::DENY_EXISTENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deny Existence: Counter target creature spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DENY_EXISTENCE, "Deny Existence", "{2}{U}").spell(
        vec![TargetSpec::creature_spell()],
        Effect::Counter {
            target: Objects::Target(0),
            exile_instead: Some(ObjectFilter::spell()),
        },
    )
}
