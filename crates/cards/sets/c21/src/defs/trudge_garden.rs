use crate::helpers::*;
use crate::ids::TRUDGE_GARDEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
// Trudge Garden: Whenever you gain life, you may pay {2}. If you do, create a 4/4 green Fungus Beast creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRUDGE_GARDEN, "Trudge Garden", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("c21", token_ids::FUNGUS_BEAST),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you gain life, you may pay {2}. If you do, create a 4/4 green Fungus Beast creature token with trample."),
    )
}
