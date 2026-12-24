use crate::ids::HIDDEN_HORROR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Hidden Horror: When this creature enters, sacrifice it unless you discard
// a creature card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIDDEN_HORROR,
        "Hidden Horror",
        "{1}{B}{B}",
        &["Horror"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Rule 118.12.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::DiscardMatching {
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you discard a creature card."),
    )
}
