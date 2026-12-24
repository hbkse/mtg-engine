use crate::ids::DECOMPOSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Decompose: Exile up to three target cards from a single graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECOMPOSE, "Decompose", "{1}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
            TargetSpec::object(ObjectFilter::card_in_graveyard())
                .optional()
                .same_zone_as(0),
            TargetSpec::object(ObjectFilter::card_in_graveyard())
                .optional()
                .same_zone_as(0),
        ],
        Effect::exile(Objects::EachTarget),
    )
}
