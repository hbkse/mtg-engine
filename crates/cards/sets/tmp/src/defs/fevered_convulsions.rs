use crate::helpers::*;
use crate::ids::FEVERED_CONVULSIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Fevered Convulsions: {2}{B}{B}: Put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FEVERED_CONVULSIONS, "Fevered Convulsions", "{B}{B}").with_ability(
        Ability::activated(
            vec![mana("{2}{B}{B}")],
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("{2}{B}{B}: Put a -1/-1 counter on target creature."),
    )
}
