use crate::ids::CONSTABLE_OF_THE_REALM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Constable of the Realm: Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two +1/+1 counters on it and it becomes renowned.)
// Whenever one or more +1/+1 counters are put on this creature, exile up to one other target nonland permanent until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSTABLE_OF_THE_REALM,
        "Constable of the Realm",
        "{4}{W}",
        &["Giant", "Soldier"],
        3,
        3,
    )
    .with_ability(Ability::renown(2))
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![
                TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))
                    .other()
                    .optional(),
            ],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, exile up to one other target nonland permanent until this creature leaves the battlefield."),
    )
}
