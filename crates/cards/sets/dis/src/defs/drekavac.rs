use crate::ids::DREKAVAC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Drekavac: When this creature enters, sacrifice it unless you discard a noncreature card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREKAVAC, "Drekavac", "{1}{B}", &["Beast"], 3, 3).with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::DiscardMatching {
                filter: ObjectFilter::card_in_hand().not_type(CardType::Creature),
            },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::attached_self(),
            )))),
        })
        .with_text(
            "When this creature enters, sacrifice it unless you discard a noncreature card.",
        ),
    )
}
