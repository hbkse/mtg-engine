use crate::ids::CONCLAVE_SLEDGE_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Conclave Sledge-Captain: Backup 1, backup 1, backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following abilities until end of turn. Each backup ability triggers separately.)
// Trample
// Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it.
pub fn card() -> CardDefinition {
    let below = || {
        vec![
            Ability::Keyword(Keyword::Trample),
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it."),
        ]
    };
    CardDefinition::creature(
        CONCLAVE_SLEDGE_CAPTAIN,
        "Conclave Sledge-Captain",
        "{5}{G}",
        &["Elephant", "Soldier"],
        4,
        4,
    )
    .with_ability(Ability::backup(1, &below()))
    .with_ability(Ability::backup(1, &below()))
    .with_backup(1, below())
}
