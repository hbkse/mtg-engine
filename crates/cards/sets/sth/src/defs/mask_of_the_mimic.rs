use crate::helpers::*;
use crate::ids::MASK_OF_THE_MIMIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mask of the Mimic: As an additional cost to cast this spell, sacrifice a creature.
// Search your library for a card with the same name as target nontoken creature, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MASK_OF_THE_MIMIC, "Mask of the Mimic", "{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().token(false))],
            Effect::search_library(
                ObjectFilter::card_in_library().same_name_as_target(0),
                1,
                CardDestination::Battlefield,
            ),
        )
}
