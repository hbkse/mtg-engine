use crate::ids::TINKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tinker: As an additional cost to cast this spell, sacrifice an artifact.
// Search your library for an artifact card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TINKER, "Tinker", "{2}{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )))
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Artifact),
                1,
                CardDestination::Battlefield,
            ),
        )
}
