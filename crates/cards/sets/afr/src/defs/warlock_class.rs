use crate::helpers::lose;
use crate::ids::WARLOCK_CLASS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Warlock Class: (Gain the next level as a sorcery to add its ability.)
// At the beginning of your end step, if a creature died this turn, each opponent loses 1 life.
// {1}{B}: Level 2
// When this Class becomes level 2, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.
// {6}{B}: Level 3
// At the beginning of your end step, each opponent loses life equal to the life they lost this turn. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::class(WARLOCK_CLASS, "Warlock Class", "{B}")
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::You),
                Condition::creature_died_this_turn(),
                vec![],
                lose(1, PlayerRef::EachOpponent),
            )
            .with_text("At the beginning of your end step, if a creature died this turn, each opponent loses 1 life."),
        )
        .class_level(
            2,
            "{1}{B}",
            vec![Ability::triggered(
                Trigger::this_class_becomes_level(2),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::Fixed(3)),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            )
            .with_text("When this Class becomes level 2, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.")],
        )
        .class_level(
            3,
            "{6}{B}",
            vec![Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::SumEvents {
                        event: EventFilter::life_lost(Who::Opponent),
                        window: Window::ThisTurn,
                    },
                },
            )
            .with_text("At the beginning of your end step, each opponent loses life equal to the life they lost this turn.")],
        )
}
