use crate::helpers::*;
use crate::ids::COGWORKERS_PUZZLEKNOT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cogworker's Puzzleknot: When this artifact enters, create a 1/1 colorless Servo artifact creature token.
// {1}{W}, Sacrifice this artifact: Create a 1/1 colorless Servo artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COGWORKERS_PUZZLEKNOT, "Cogworker's Puzzleknot", "{2}")
        .with_ability(Ability::when_enters(Effect::create_tokens(token("kld", token_ids::SERVO), 1)).with_text("When this artifact enters, create a 1/1 colorless Servo artifact creature token."))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("kld", token_ids::SERVO), 1),
            )
            .with_text("{1}{W}, Sacrifice this artifact: Create a 1/1 colorless Servo artifact creature token."),
        )
}
