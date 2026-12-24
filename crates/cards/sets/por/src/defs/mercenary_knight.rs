use crate::ids::MERCENARY_KNIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Mercenary Knight: When this creature enters, sacrifice it unless you discard a creature card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCENARY_KNIGHT,
        "Mercenary Knight",
        "{2}{B}",
        &["Human", "Mercenary", "Knight"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::DiscardMatching {
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you discard a creature card."),
    )
}
