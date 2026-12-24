use crate::helpers::*;
use crate::ids::SALLY_PRIDE_LIONESS_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Sally Pride, Lioness Leader: When Sally Pride enters, create X 2/2 red Mutant creature tokens, where X is the number of nontoken creatures you control.
// Whenever Sally Pride attacks, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALLY_PRIDE_LIONESS_LEADER,
        "Sally Pride, Lioness Leader",
        "{3}{W}{W}",
        &["Cat", "Mutant", "Rebel"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("tmt", token_ids::MUTANT_2_2_RED)),
                count: count(creatures_you_control().token(false)),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When Sally Pride enters, create X 2/2 red Mutant creature tokens, where X is the number of nontoken creatures you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("Whenever Sally Pride attacks, put a +1/+1 counter on each creature you control."),
    )
}
