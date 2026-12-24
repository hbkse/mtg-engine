use crate::ids::ENTRUST_THE_SPARK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Entrust the Spark: You may sacrifice a planeswalker. If you do, search your library for a planeswalker card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENTRUST_THE_SPARK, "Entrust the Spark", "{3}{G}{U}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .you_control(),
            },
            then: Some(Box::new(Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Planeswalker),
                1,
                CardDestination::Battlefield,
            ))),
            otherwise: None,
        },
    )
}
