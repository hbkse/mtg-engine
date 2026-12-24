use crate::helpers::*;
use crate::ids::TERROR_OF_MOUNT_VELUS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Terror of Mount Velus: Flying, double strike. When this creature enters, creatures you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERROR_OF_MOUNT_VELUS,
        "Terror of Mount Velus",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Flying, DoubleStrike])
    .with_ability(Ability::when_enters(Effect::gain_keyword(
        Objects::Matching(creatures_you_control()),
        DoubleStrike,
    )).with_text("When this creature enters, creatures you control gain double strike until end of turn."))
}
