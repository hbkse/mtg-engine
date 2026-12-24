use crate::helpers::*;
use crate::ids::MUSTER_THE_DEPARTED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Muster the Departed: When this enchantment enters, create a 1/1 white Spirit creature token with flying.
// Morbid — At the beginning of your end step, if a creature died this turn, populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MUSTER_THE_DEPARTED, "Muster the Departed", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("mh3", token_ids::SPIRIT_1_1_WHITE_FLYING),
                1,
            ))
            .with_text("When this enchantment enters, create a 1/1 white Spirit creature token with flying."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::creature_died_this_turn(),
                vec![],
                Effect::populate(),
            )
            .with_text("Morbid — At the beginning of your end step, if a creature died this turn, populate."),
        )
}
