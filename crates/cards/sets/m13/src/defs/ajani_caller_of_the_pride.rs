use crate::helpers::*;
use crate::ids::AJANI_CALLER_OF_THE_PRIDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ajani, Caller of the Pride: +1: Put a +1/+1 counter on up to one target creature. −3: Target creature gains flying and double strike until end of turn. −8: Create X 2/2 white Cat creature tokens, where X is your life total.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_CALLER_OF_THE_PRIDE,
        "Ajani, Caller of the Pride",
        "{1}{W}{W}",
        "Ajani",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("+1: Put a +1/+1 counter on up to one target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Flying),
                Effect::gain_keyword(Objects::Target(0), DoubleStrike),
            ]),
        )
        .with_text("−3: Target creature gains flying and double strike until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("fdn", token_ids::CAT_2_2_WHITE)),
                count: Amount::LifeOf(PlayerRef::Controller),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("−8: Create X 2/2 white Cat creature tokens, where X is your life total."),
    )
}
