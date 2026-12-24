use crate::helpers::*;
use crate::ids::CHIRA_ALL_IN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;

// Chira, All In: Whenever you discard one or more cards at random, select one or more targets at random, choose one or more modes at random, flip one or more coins, or roll one or more dice, put a +1/+1 counter on Chira and create a tapped Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIRA_ALL_IN,
        "Chira, All In",
        "{3}{R}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::OneOrMore(EventFilter::chose_at_random(Who::You)),
                Trigger::OneOrMore(EventFilter::flipped_coins(Who::You)),
                Trigger::rolls_dice(Who::You),
            ]),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("mbc", token_ids::TREASURE)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
        .with_text("Whenever you discard one or more cards at random, select one or more targets at random, choose one or more modes at random, flip one or more coins, or roll one or more dice, put a +1/+1 counter on Chira and create a tapped Treasure token."),
    )
}
