use crate::ids::WATERSPOUT_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Waterspout Djinn: Flying
// At the beginning of your upkeep, sacrifice this creature unless you return an untapped Island you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATERSPOUT_DJINN,
        "Waterspout Djinn",
        "{2}{U}{U}",
        &["Djinn"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::return_to_hand(
                    ObjectFilter::permanent()
                        .subtype("Island")
                        .you_control()
                        .tapped(false),
                ),
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you return an untapped Island you control to its owner's hand."),
    )
}
