use crate::helpers::*;
use crate::ids::DRAKE_HAVEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Drake Haven: Whenever you cycle or discard a card, you may pay {1}. If you do, create a 2/2 blue Drake creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRAKE_HAVEN, "Drake Haven", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("akh", token_ids::DRAKE_2_2_BLUE),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cycle or discard a card, you may pay {1}. If you do, create a 2/2 blue Drake creature token with flying."),
    )
}
