use crate::ids::RAKDOS_LORD_OF_RIOTS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Rakdos, Lord of Riots: You can't cast Rakdos unless an opponent lost life this turn.
// Flying, trample
// Creature spells you cast cost {1} less to cast for each 1 life your opponents have lost this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_LORD_OF_RIOTS,
        "Rakdos, Lord of Riots",
        "{B}{B}{R}{R}",
        &["Demon"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::CastOnly(Condition::opponent_lost_life_this_turn()))
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: ObjectFilter::spell()
            .you_control()
            .with_type(CardType::Creature),
        amount: Amount::SumEvents {
            event: EventFilter::life_lost(Who::Opponent),
            window: Window::ThisTurn,
        },
    }))
}
