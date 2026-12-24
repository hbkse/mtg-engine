use crate::helpers::*;
use crate::ids::MERFOLK_SKYDIVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Merfolk Skydiver: Flying
// When this creature enters, put a +1/+1 counter on target creature you control.
// {3}{G}{U}: Proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_SKYDIVER,
        "Merfolk Skydiver",
        "{G}{U}",
        &["Merfolk", "Mutant"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{G}{U}")], vec![], Effect::Proliferate)
            .with_text("{3}{G}{U}: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
