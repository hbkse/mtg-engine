use crate::helpers::*;
use crate::ids::MYR_SCRAPLING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Myr Scrapling: Sacrifice this creature: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_SCRAPLING, "Myr Scrapling", "{1}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("Sacrifice this creature: Put a +1/+1 counter on target creature."),
        )
}
