use crate::helpers::*;
use crate::ids::ARMOR_THRULL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Armor Thrull: {T}, Sacrifice this creature: Put a +1/+2 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARMOR_THRULL, "Armor Thrull", "{2}{B}", &["Thrull"], 1, 3)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::power_toughness(1, 2), 1),
            )
            .with_text("{T}, Sacrifice this creature: Put a +1/+2 counter on target creature."),
        )
}
