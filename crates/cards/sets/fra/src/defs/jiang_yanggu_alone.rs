use crate::helpers::*;
use crate::ids::JIANG_YANGGU_ALONE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Jiang Yanggu, Alone: Menace. Whenever a creature you control attacks a player alone, discard a card, then draw a card. Then put a +1/+1 counter on that creature for each card you've discarded this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JIANG_YANGGU_ALONE,
        "Jiang Yanggu, Alone",
        "{4}{R}",
        &["Human", "Berserker"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AttacksPlayerAlone(creatures_you_control()),
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
                },
                Effect::draw(1),
                Effect::PutCounters {
                    on: Objects::Triggering,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::cards_discarded_this_turn(),
                },
            ]),
        )
        .with_text("Whenever a creature you control attacks a player alone, discard a card, then draw a card. Then put a +1/+1 counter on that creature for each card you've discarded this turn."),
    )
}
