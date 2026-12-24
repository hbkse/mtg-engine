use crate::helpers::*;
use crate::ids::AMOK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Amok: {1}, Discard a card at random: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AMOK, "Amok", "{1}{R}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::DiscardAtRandom],
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("{1}, Discard a card at random: Put a +1/+1 counter on target creature."),
    )
}
