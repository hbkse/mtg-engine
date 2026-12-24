use crate::helpers::*;
use crate::ids::COMPANY_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Company Commander: Command Section — When this creature enters, create a number of 1/1 white Soldier creature tokens equal to the number of opponents you have.
// Bring it Down! — Whenever this creature attacks, creatures you control gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COMPANY_COMMANDER, "Company Commander", "{2}{W}{B}", &["Human", "Soldier"], 2, 4)
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("40k", token_ids::SOLDIER_1_1_WHITE),
                Amount::CountPlayers { players: PlayerRef::EachOpponent, condition: Box::new(Condition::All(vec![])) },
            ))
            .with_text("Command Section — When this creature enters, create a number of 1/1 white Soldier creature tokens equal to the number of opponents you have."),
        )
        .with_ability(
            Ability::when_attacks(Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Deathtouch))
                .with_text("Bring it Down! — Whenever this creature attacks, creatures you control gain deathtouch until end of turn."),
        )
}
