use crate::helpers::*;
use crate::ids::ALTAR_OF_BONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Altar of Bone: As an additional cost to cast this spell, sacrifice a creature.
// Search your library for a creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALTAR_OF_BONE, "Altar of Bone", "{G}{W}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Creature),
                1,
                CardDestination::Hand,
            ),
        )
}
