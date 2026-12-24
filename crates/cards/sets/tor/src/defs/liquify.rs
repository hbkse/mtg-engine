use crate::ids::LIQUIFY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liquify: Counter target spell with mana value 3 or less. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIQUIFY, "Liquify", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().max_mana_value(3))],
        Effect::Counter {
            target: Objects::Target(0),
            exile_instead: Some(ObjectFilter::spell()),
        },
    )
}
