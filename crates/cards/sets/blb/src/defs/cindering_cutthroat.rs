use crate::helpers::*;
use crate::ids::CINDERING_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Cindering Cutthroat: This creature enters with a +1/+1 counter on it if an opponent lost life this turn.
// {1}{B/R}: This creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CINDERING_CUTTHROAT,
        "Cindering Cutthroat",
        "{2}{B/R}",
        &["Lizard", "Assassin"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::opponent_lost_life_this_turn()),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B/R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Menace),
        )
        .with_text("{1}{B/R}: This creature gains menace until end of turn."),
    )
}
