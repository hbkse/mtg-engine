use crate::ids::ABANDON_ATTACHMENTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Abandon Attachments: You may discard a card. If you do, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABANDON_ATTACHMENTS, "Abandon Attachments", "{1}{U/R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(2))),
                otherwise: None,
            },
        )
}
