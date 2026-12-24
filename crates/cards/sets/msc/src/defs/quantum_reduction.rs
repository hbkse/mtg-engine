use crate::helpers::*;
use crate::ids::QUANTUM_REDUCTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Quantum Reduction: Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 2 or more.)
// You may cast this spell as though it had flash if it's cast using teamwork.
// Enchant creature
// Enchanted creature gets -5/-0 and loses all abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        QUANTUM_REDUCTION,
        "Quantum Reduction",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::teamwork(2))
    // Rule 601.3c: judged with the costs its caster declares.
    .with_ability(Ability::FlashIf(Condition::CastUsingTeamwork))
    .with_ability(Ability::anthem(ObjectFilter::attached(), -5, 0))
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    }))
}
