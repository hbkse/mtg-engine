use crate::helpers::*;
use crate::ids::KURBIS_HARVEST_CELEBRANT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kurbis, Harvest Celebrant: Kurbis enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast it.
// Remove a +1/+1 counter from Kurbis: Prevent all damage that would be dealt this turn to another target creature with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KURBIS_HARVEST_CELEBRANT,
        "Kurbis, Harvest Celebrant",
        "{X}{G}{G}",
        &["Treefolk"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: mana_spent_on(Objects::This),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 1,
            }],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .with_counter(CounterKind::PlusOnePlusOne)
                    .other(),
            )],
            DamageShield::to(DamageTo::Target(0)).effect(),
        )
        .with_text("Remove a +1/+1 counter from Kurbis: Prevent all damage that would be dealt this turn to another target creature with a +1/+1 counter on it."),
    )
}
