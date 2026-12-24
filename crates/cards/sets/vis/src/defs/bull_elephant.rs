use crate::helpers::*;
use crate::ids::BULL_ELEPHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Bull Elephant: When this creature enters, sacrifice it unless you return two Forests you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BULL_ELEPHANT,
        "Bull Elephant",
        "{3}{G}",
        &["Elephant"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::permanent().subtype("Forest").you_control(),
                            2,
                        )
                        .named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                    payable: Some(control_at_least(
                        ObjectFilter::permanent().subtype("Forest").you_control(),
                        2,
                    )),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you return two Forests you control to their owner's hand."),
    )
}
