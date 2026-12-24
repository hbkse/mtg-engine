use crate::helpers::*;
use crate::ids::OKOYE_DORA_MILAJE_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Okoye, Dora Milaje Leader: When Okoye enters, create two 1/1 white Soldier creature tokens.
// Attacking creature tokens you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OKOYE_DORA_MILAJE_LEADER,
        "Okoye, Dora Milaje Leader",
        "{3}{W}",
        &["Human", "Warrior", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("msh", token_ids::SOLDIER_1_1_WHITE),
            2,
        ))
        .with_text("When Okoye enters, create two 1/1 white Soldier creature tokens."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .you_control()
            .token(true)
            .attacking(),
        Keyword::FirstStrike,
    ))
}
