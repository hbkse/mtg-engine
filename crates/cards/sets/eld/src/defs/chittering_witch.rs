use crate::helpers::*;
use crate::ids::CHITTERING_WITCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chittering Witch: When this creature enters, create a number of 1/1 black Rat creature tokens equal to the number of opponents you have.
// {1}{B}, Sacrifice a creature: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHITTERING_WITCH,
        "Chittering Witch",
        "{3}{B}",
        &["Human", "Warlock"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("eld", token_ids::RAT_1_1_BLACK),
            Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            },
        ))
        .with_text("When this creature enters, create a number of 1/1 black Rat creature tokens equal to the number of opponents you have."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -2),
        )
        .with_text("{1}{B}, Sacrifice a creature: Target creature gets -2/-2 until end of turn."),
    )
}
