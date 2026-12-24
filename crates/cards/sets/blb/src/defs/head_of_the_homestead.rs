use crate::helpers::*;
use crate::ids::HEAD_OF_THE_HOMESTEAD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Head of the Homestead: When this creature enters, create two 1/1 white Rabbit creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEAD_OF_THE_HOMESTEAD,
        "Head of the Homestead",
        "{3}{G/W}{G/W}",
        &["Rabbit", "Citizen"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("blb", token_ids::RABBIT), 2))
            .with_text("When this creature enters, create two 1/1 white Rabbit creature tokens."),
    )
}
