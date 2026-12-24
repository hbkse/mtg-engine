use crate::helpers::*;
use crate::ids::SKYWISE_TEACHINGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use crate::token_ids;

// Skywise Teachings: Whenever you cast a noncreature spell, you may pay {1}{U}. If you do, create a 2/2 blue Djinn Monk creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SKYWISE_TEACHINGS, "Skywise Teachings", "{3}{U}").with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{1}{U}"), life: 0 },
                then: Some(Box::new(Effect::create_tokens(token("dtk", token_ids::DJINN_MONK), 1))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a noncreature spell, you may pay {1}{U}. If you do, create a 2/2 blue Djinn Monk creature token with flying."),
    )
}
