use crate::helpers::*;
use crate::ids::FOUNDING_OF_OMASHU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Founding of Omashu: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create two 1/1 white Ally creature tokens.
// II — You may discard a card. If you do, draw a card.
// III — Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(FOUNDING_OF_OMASHU, "Founding of Omashu", "{2}{R}")
        .with_ability(
            Ability::chapter(&[1], vec![], create_ally(2))
                .with_text("I — Create two 1/1 white Ally creature tokens."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("II — You may discard a card. If you do, draw a card."),
        )
        .with_ability(
            Ability::chapter(&[3], vec![], pump_team(1, 0))
                .with_text("III — Creatures you control get +1/+0 until end of turn."),
        )
}
