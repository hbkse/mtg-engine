use crate::ids::CROP_ROTATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Crop Rotation: As an additional cost to cast this spell, sacrifice a land.
// Search your library for a land card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CROP_ROTATION, "Crop Rotation", "{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )))
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Land),
                1,
                CardDestination::Battlefield,
            ),
        )
}
