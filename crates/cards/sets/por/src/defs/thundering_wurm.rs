use crate::ids::THUNDERING_WURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Thundering Wurm: When this creature enters, sacrifice it unless you discard a land card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERING_WURM,
        "Thundering Wurm",
        "{2}{G}",
        &["Wurm"],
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
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you discard a land card."),
    )
}
