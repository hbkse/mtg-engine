use crate::helpers::*;
use crate::ids::HARE_APPARENT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Hare Apparent: When this creature enters, create a number of 1/1 white Rabbit creature tokens equal to the number of other creatures you control named Hare Apparent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARE_APPARENT,
        "Hare Apparent",
        "{1}{W}",
        &["Rabbit", "Noble"],
        2,
        2,
    )
    .with_ability(Ability::when_enters(Effect::CreateTokens {
        player: PlayerRef::Controller,
        token: Box::new(token("fdn", token_ids::RABBIT)),
        count: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control().other().named("Hare Apparent")),
            what: Aggregate::Count,
        },
        tapped: false,
        counters: vec![],
        attached_to: None,
    }).with_text("When this creature enters, create a number of 1/1 white Rabbit creature tokens equal to the number of other creatures you control named Hare Apparent."))
}
