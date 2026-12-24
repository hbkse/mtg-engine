use crate::helpers::*;
use crate::ids::PERSON_OF_INTEREST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Person of Interest: When this creature enters, suspect it. Create a 2/2 white and blue Detective creature token. (A suspected creature has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERSON_OF_INTEREST,
        "Person of Interest",
        "{3}{R}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::suspect(Objects::This),
            Effect::create_tokens(token("mkm", token_ids::DETECTIVE), 1),
        ]))
        .with_text("When this creature enters, suspect it. Create a 2/2 white and blue Detective creature token. (A suspected creature has menace and can't block.)"),
    )
}
