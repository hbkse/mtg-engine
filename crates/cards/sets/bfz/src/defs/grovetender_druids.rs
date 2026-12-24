use crate::helpers::*;
use crate::ids::GROVETENDER_DRUIDS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Grovetender Druids: Rally — Whenever this creature or another Ally you control enters, you may pay {1}. If you do, create a 1/1 green Plant creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROVETENDER_DRUIDS,
        "Grovetender Druids",
        "{2}{G}{W}",
        &["Elf", "Druid", "Ally"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("bfz", token_ids::PLANT_1_1_GREEN),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, you may pay {1}. If you do, create a 1/1 green Plant creature token."),
    )
}
