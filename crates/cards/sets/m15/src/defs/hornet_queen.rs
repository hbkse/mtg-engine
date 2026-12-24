use crate::helpers::*;
use crate::ids::HORNET_QUEEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hornet Queen: Flying, deathtouch
// When this creature enters, create four 1/1 green Insect creature tokens with flying and deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORNET_QUEEN,
        "Hornet Queen",
        "{4}{G}{G}{G}",
        &["Insect"],
        2,
        2,
    )
    .with_keywords(&[Flying, Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m15", token_ids::INSECT_1_1_GREEN_FLYING_DEATHTOUCH),
            4,
        ))
        .with_text("When this creature enters, create four 1/1 green Insect creature tokens with flying and deathtouch."),
    )
}
