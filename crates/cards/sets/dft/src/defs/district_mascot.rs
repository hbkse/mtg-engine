use crate::helpers::*;
use crate::ids::DISTRICT_MASCOT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// District Mascot: This creature enters with a +1/+1 counter on it.
// {1}{G}, Remove two +1/+1 counters from this creature: Destroy target artifact.
// Whenever this creature attacks while saddled, put a +1/+1 counter on it.
// Saddle 1
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISTRICT_MASCOT,
        "District Mascot",
        "{G}",
        &["Dog", "Mount"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{G}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 2,
                },
            ],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "{1}{G}, Remove two +1/+1 counters from this creature: Destroy target artifact.",
        ),
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever this creature attacks while saddled, put a +1/+1 counter on it."),
    )
    .with_ability(Ability::saddle(1))
}
