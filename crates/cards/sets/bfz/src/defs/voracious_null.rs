use crate::helpers::*;
use crate::ids::VORACIOUS_NULL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Voracious Null: {1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VORACIOUS_NULL, "Voracious Null", "{2}{B}", &["Zombie"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{B}"),
                    Cost::sacrifice_permanents(creatures_you_control().other(), 1, vec![]),
                ],
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
            )
            .activate_only_as_sorcery()
            .with_text("{1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature. Activate only as a sorcery."),
        )
}
