use crate::helpers::*;
use crate::ids::MEGATHERIUM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Megatherium: Trample
// When this creature enters, sacrifice it unless you pay {1} for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEGATHERIUM, "Megatherium", "{2}{G}", &["Beast"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                // Rule 608.2h: the hand is counted as the cost is asked for.
                cost: ResolutionCost::ManaAmount {
                    amount: count(ObjectFilter::card_in_hand().you_own()),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            })
            .with_text("When this creature enters, sacrifice it unless you pay {1} for each card in your hand."),
        )
}
