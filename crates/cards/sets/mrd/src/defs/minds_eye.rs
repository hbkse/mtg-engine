use crate::helpers::*;
use crate::ids::MINDS_EYE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;

// Mind's Eye: Whenever an opponent draws a card, you may pay {1}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MINDS_EYE, "Mind's Eye", "{5}").with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, None),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever an opponent draws a card, you may pay {1}. If you do, draw a card."),
    )
}
