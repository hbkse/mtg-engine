use crate::helpers::*;
use crate::ids::AANG_AND_KATARA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Aang and Katara: Whenever Aang and Katara enter or attack, create X 1/1 white Ally creature tokens, where X is the number of tapped artifacts and/or creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AANG_AND_KATARA,
        "Aang and Katara",
        "{3}{G}{W}{U}",
        &["Human", "Avatar", "Ally"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("tla", token_ids::ALLY),
                count(artifact_or_creature().you_control().tapped(true)),
            ),
        )
        .with_text("Whenever Aang and Katara enter or attack, create X 1/1 white Ally creature tokens, where X is the number of tapped artifacts and/or creatures you control."),
    )
}
