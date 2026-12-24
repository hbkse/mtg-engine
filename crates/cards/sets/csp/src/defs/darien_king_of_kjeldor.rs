use crate::helpers::*;
use crate::ids::DARIEN_KING_OF_KJELDOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Darien, King of Kjeldor: Whenever you're dealt damage, you may create that many 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARIEN_KING_OF_KJELDOR,
        "Darien, King of Kjeldor",
        "{4}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for all the damage dealt at the same time.
            Trigger::player_dealt_damage(Who::You, None),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("csp", token_ids::SOLDIER_1_1_WHITE),
                    Amount::EventAmount,
                )),
            },
        )
        .with_text("Whenever you're dealt damage, you may create that many 1/1 white Soldier creature tokens."),
    )
}
