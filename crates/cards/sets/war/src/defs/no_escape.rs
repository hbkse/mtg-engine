use crate::ids::NO_ESCAPE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// No Escape: Counter target creature or planeswalker spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
// Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NO_ESCAPE, "No Escape", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Planeswalker]),
        )],
        Effect::seq(vec![
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            },
            Effect::scry(1),
        ]),
    )
}
