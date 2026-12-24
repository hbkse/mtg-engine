use crate::helpers::*;
use crate::ids::HELIODS_PUNISHMENT;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity,
};
use mtg_engine_core::target::ObjectFilter;

// Heliod's Punishment: Enchant creature
// This Aura enters with four task counters on it.
// Enchanted creature can't attack or block. It loses all abilities and has "{T}: Remove a task counter from Heliod's Punishment. Then if it has no task counters on it, destroy Heliod's Punishment."
pub fn card() -> CardDefinition {
    let aura = || ObjectFilter::permanent().granting_source();
    CardDefinition::aura(
        HELIODS_PUNISHMENT,
        "Heliod's Punishment",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("task"),
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        add_abilities: vec![Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::Matching(aura()),
                    counter: named("task"),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::Quantity {
                            of: Objects::Matching(aura()),
                            what: Quantity::Counters(named("task")),
                        },
                        n: 0,
                    },
                    Effect::Destroy(Objects::Matching(aura())),
                ),
            ]),
        )
        .with_text("{T}: Remove a task counter from Heliod's Punishment. Then if it has no task counters on it, destroy Heliod's Punishment.")],
        ..Default::default()
    }))
}
