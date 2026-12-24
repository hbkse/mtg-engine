use crate::helpers::*;
use crate::ids::SAVAGE_ORDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Savage Order: As an additional cost to cast this spell, sacrifice a creature with power 4 or greater.
// Search your library for a Dinosaur creature card, put it onto the battlefield, then shuffle. It gains indestructible until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAVAGE_ORDER, "Savage Order", "{2}{G}{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control().min_power(4),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .subtype("Dinosaur"),
                    1,
                    CardDestination::Battlefield,
                )
                .named("found"),
                Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                    Objects::named("found"),
                    Keyword::Indestructible,
                ))),
            ]),
        )
}
