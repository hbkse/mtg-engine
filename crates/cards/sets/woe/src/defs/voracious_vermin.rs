use crate::helpers::*;
use crate::ids::VORACIOUS_VERMIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Voracious Vermin: When this creature enters, create a 1/1 black Rat creature token with "This token can't block."
// Whenever another creature you control dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VORACIOUS_VERMIN, "Voracious Vermin", "{2}{B}", &["Rat"], 2, 1)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                1,
            ))
            .with_text("When this creature enters, create a 1/1 black Rat creature token with \"This token can't block.\""),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other()),
                vec![],
                plus_one(Objects::This, 1),
            )
            .with_text("Whenever another creature you control dies, put a +1/+1 counter on this creature."),
        )
}
