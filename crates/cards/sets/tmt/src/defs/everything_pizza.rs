use crate::helpers::*;
use crate::ids::EVERYTHING_PIZZA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Everything Pizza: When this artifact enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {2}{W}{U}{B}{R}{G}, {T}, Sacrifice this artifact: Target player gains 3 life and draws a card. Each of your opponents discards a card. This artifact deals 3 damage to any target. Put three +1/+1 counters on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EVERYTHING_PIZZA, "Everything Pizza", "{2}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::when_enters(search_basic_lands(1, CardDestination::Hand))
                .with_text("When this artifact enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{U}{B}{R}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![
                    TargetSpec::player(),
                    TargetSpec::any_target().separate_word(),
                    TargetSpec::creature().optional().separate_word(),
                ],
                Effect::seq(vec![
                    Effect::GainLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(3),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                    discard_for(1, PlayerRef::EachOpponent),
                    Effect::damage(3, 1),
                    Effect::PutCounters {
                        on: Objects::Target(2),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(3),
                    },
                ]),
            )
            .with_text("{2}{W}{U}{B}{R}{G}, {T}, Sacrifice this artifact: Target player gains 3 life and draws a card. Each of your opponents discards a card. This artifact deals 3 damage to any target. Put three +1/+1 counters on up to one target creature."),
        )
}
