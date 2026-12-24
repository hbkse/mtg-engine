use crate::helpers::*;
use crate::ids::EMISSARY_GREEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Emissary Green: Whenever Emissary Green attacks, starting with you, each player votes for profit or security. You create a number of Treasure tokens equal to twice the number of profit votes. Put a number of +1/+1 counters on each creature you control equal to the number of security votes.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMISSARY_GREEN,
        "Emissary Green",
        "{4}{G}",
        &["Human", "Advisor"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::vote(&["profit", "security"]),
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("clu", token_ids::TREASURE)),
                    count: Amount::Scaled(Box::new(Amount::votes(0)), 2),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
                Effect::PutCounters {
                    on: Objects::Matching(creatures_you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::votes(1),
                },
            ]),
        )
        .with_text("Whenever Emissary Green attacks, starting with you, each player votes for profit or security. You create a number of Treasure tokens equal to twice the number of profit votes. Put a number of +1/+1 counters on each creature you control equal to the number of security votes."),
    )
}
