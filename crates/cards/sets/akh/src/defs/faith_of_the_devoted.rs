use crate::helpers::*;
use crate::ids::FAITH_OF_THE_DEVOTED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Faith of the Devoted: Whenever you cycle or discard a card, you may pay {1}. If you do, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FAITH_OF_THE_DEVOTED, "Faith of the Devoted", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(drain(2))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cycle or discard a card, you may pay {1}. If you do, each opponent loses 2 life and you gain 2 life."),
    )
}
