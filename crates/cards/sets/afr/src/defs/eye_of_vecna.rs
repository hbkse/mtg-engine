use crate::helpers::*;
use crate::ids::EYE_OF_VECNA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Eye of Vecna: When Eye of Vecna enters, you draw a card and you lose 2 life.
// At the beginning of your upkeep, you may pay {2}. If you do, you draw a card and you lose 2 life.
pub fn card() -> CardDefinition {
    let draw_and_lose = || Effect::seq(vec![Effect::draw(1), lose(2, PlayerRef::Controller)]);
    CardDefinition::artifact(EYE_OF_VECNA, "Eye of Vecna", "{2}")
        .legendary()
        .with_ability(
            Ability::when_enters(draw_and_lose())
                .with_text("When Eye of Vecna enters, you draw a card and you lose 2 life."),
        )
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(draw_and_lose())),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your upkeep, you may pay {2}. If you do, you draw a card and you lose 2 life."),
        )
}
