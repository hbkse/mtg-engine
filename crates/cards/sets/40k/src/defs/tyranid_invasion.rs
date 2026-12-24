use crate::helpers::*;
use crate::ids::TYRANID_INVASION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Tyranid Invasion: Create a number of 3/3 green Tyranid Warrior creature tokens with trample equal to the number of opponents you have.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TYRANID_INVASION, "Tyranid Invasion", "{3}{G}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("40k", token_ids::TYRANID_WARRIOR),
            Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
        ),
    )
}
