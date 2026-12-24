use crate::helpers::*;
use crate::ids::THE_ASTONISHING_ANT_MAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;

// The Astonishing Ant-Man: Whenever you draw a card, put a +1/+1 counter on The Astonishing Ant-Man.
// {2}{G}, {T}, Remove any number of +1/+1 counters from The Astonishing Ant-Man: Create that many 1/1 green Insect creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_ASTONISHING_ANT_MAN,
        "The Astonishing Ant-Man",
        "{G}{U}",
        &["Human", "Scientist", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on The Astonishing Ant-Man."),
    )
    .with_ability(
        // Rule 107.3a: the number removed is announced like X.
        Ability::activated(
            vec![
                mana("{2}{G}"),
                Cost::Tap,
                Cost::RemoveXCounters(CounterKind::PlusOnePlusOne),
            ],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("msh", token_ids::INSECT_1_1_GREEN)),
                count: Amount::X,
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("{2}{G}, {T}, Remove any number of +1/+1 counters from The Astonishing Ant-Man: Create that many 1/1 green Insect creature tokens."),
    )
}
