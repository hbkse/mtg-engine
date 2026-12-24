use crate::ids::FAERIE_TRICKERY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Faerie Trickery: Counter target non-Faerie spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAERIE_TRICKERY, "Faerie Trickery", "{1}{U}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Faerie"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::spell().not_subtype("Faerie"),
            )],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            },
        )
}
