use crate::helpers::*;
use crate::ids::FERRAFOR_YOUNG_YEW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ferrafor, Young Yew: When Ferrafor enters, create a number of 1/1 green Saproling creature tokens equal to the number of counters among creatures target player controls.
// {T}: Double the number of each kind of counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERRAFOR_YOUNG_YEW,
        "Ferrafor, Young Yew",
        "{6}{G}",
        &["Treefolk", "Druid"],
        4,
        7,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ecc", token_ids::SAPROLING),
                Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                    what: Aggregate::TotalCountersOfAllKinds,
                },
            ),
        )
        .with_text("When Ferrafor enters, create a number of 1/1 green Saproling creature tokens equal to the number of counters among creatures target player controls."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: None,
            },
        )
        .with_text("{T}: Double the number of each kind of counter on target creature."),
    )
}
