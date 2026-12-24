use crate::helpers::*;
use crate::ids::FILIGREE_VECTOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Filigree Vector: When this creature enters, put a +1/+1 counter on each of any number of target creatures and a charge counter on each of any number of target artifacts.
// {1}, {T}, Sacrifice another artifact: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        FILIGREE_VECTOR,
        "Filigree Vector",
        "{3}{W}",
        &["Phyrexian", "Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::creature().any_number(),
                TargetSpec::object(artifact()).any_number().separate_word(),
            ],
            Effect::seq(vec![
                put_counters(
                    Objects::TargetsOfInstance(0),
                    CounterKind::PlusOnePlusOne,
                    1,
                ),
                put_counters(
                    Objects::TargetsOfInstance(1),
                    CounterKind::Named("charge".into()),
                    1,
                ),
            ]),
        )
        .with_text("When this creature enters, put a +1/+1 counter on each of any number of target creatures and a charge counter on each of any number of target artifacts."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(artifact().you_control().other()),
            ],
            vec![],
            Effect::Proliferate,
        )
        .with_text("{1}, {T}, Sacrifice another artifact: Proliferate."),
    )
}
