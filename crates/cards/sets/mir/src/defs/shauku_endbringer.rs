use crate::helpers::*;
use crate::ids::SHAUKU_ENDBRINGER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shauku, Endbringer: Flying
// Shauku can't attack if there's another creature on the battlefield.
// At the beginning of your upkeep, you lose 3 life.
// {T}: Exile target creature and put a +1/+1 counter on Shauku.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAUKU_ENDBRINGER,
        "Shauku, Endbringer",
        "{5}{B}{B}",
        &["Vampire"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        one_exists(ObjectFilter::creature().other()),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            lose(3, PlayerRef::Controller),
        )
        .with_text("At the beginning of your upkeep, you lose 3 life."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                plus_one_counter(Objects::This),
            ]),
        )
        .with_text("{T}: Exile target creature and put a +1/+1 counter on Shauku."),
    )
}
