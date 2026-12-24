use crate::helpers::*;
use crate::ids::VAMPIRE_SOCIALITE;
use mtg_engine_core::ability::{Ability, Keyword::Menace, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vampire Socialite: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, if an opponent lost life this turn, put a +1/+1 counter on each other Vampire you control.
// As long as an opponent lost life this turn, each other Vampire you control enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    let other_vampires = || {
        ObjectFilter::permanent()
            .subtype("Vampire")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        VAMPIRE_SOCIALITE,
        "Vampire Socialite",
        "{B}{R}",
        &["Vampire", "Noble"],
        2,
        2,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::opponent_lost_life_this_turn(),
            vec![],
            plus_one_counter_on(Objects::Matching(other_vampires())),
        )
        .with_text("When this creature enters, if an opponent lost life this turn, put a +1/+1 counter on each other Vampire you control."),
    )
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: other_vampires(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::opponent_lost_life_this_turn()),
    }))
}
