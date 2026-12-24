use crate::helpers::*;
use crate::ids::STEELBANE_HYDRA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Steelbane Hydra: This creature enters with X +1/+1 counters on it.
// {2}{G}, Remove a +1/+1 counter from this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEELBANE_HYDRA,
        "Steelbane Hydra",
        "{X}{G}{G}",
        &["Turtle", "Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{G}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                },
            ],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{G}, Remove a +1/+1 counter from this creature: Destroy target artifact or enchantment."),
    )
}
