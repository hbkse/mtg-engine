use crate::helpers::*;
use crate::ids::URZAS_MITER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Urza's Miter: Whenever an artifact you control is put into a graveyard from the battlefield, if it wasn't sacrificed, you may pay {3}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URZAS_MITER, "Urza's Miter", "{3}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::dies(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )
                .without(EventPredicate::BySacrifice),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever an artifact you control is put into a graveyard from the battlefield, if it wasn't sacrificed, you may pay {3}. If you do, draw a card."),
    )
}
