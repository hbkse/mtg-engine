use crate::helpers::*;
use crate::ids::CORAL_BARRIER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Coral Barrier: Defender (This creature can't attack.)
// When this creature enters, create a 1/1 blue Squid creature token with islandwalk. (It can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORAL_BARRIER,
        "Coral Barrier",
        "{2}{U}",
        &["Wall"],
        1,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("m15", token_ids::SQUID), 1),
        )
        .with_text("When this creature enters, create a 1/1 blue Squid creature token with islandwalk."),
    )
}
