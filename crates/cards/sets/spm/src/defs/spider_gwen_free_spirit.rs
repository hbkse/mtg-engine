use crate::ids::SPIDER_GWEN_FREE_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Spider-Gwen, Free Spirit: Reach
// Whenever Spider-Gwen becomes tapped, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_GWEN_FREE_SPIRIT,
        "Spider-Gwen, Free Spirit",
        "{2}{R}",
        &["Spider", "Human", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever Spider-Gwen becomes tapped, you may discard a card. If you do, draw a card.",
        ),
    )
}
