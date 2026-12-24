use crate::ids::RATS_FEAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Rats' Feast: Exile X target cards from a single graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RATS_FEAST, "Rats' Feast", "{X}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard())
                .exactly(Amount::X)
                .together(Together::SameOwner),
        ],
        Effect::exile(Objects::EachTarget),
    )
}
