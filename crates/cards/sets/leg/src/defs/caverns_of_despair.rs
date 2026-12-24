use crate::ids::CAVERNS_OF_DESPAIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Caverns of Despair: No more than two creatures can attack each combat.
// No more than two creatures can block each combat.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CAVERNS_OF_DESPAIR, "Caverns of Despair", "{2}{R}{R}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::Static(StaticAbility::MaxAttackersEachCombat {
            n: 2,
            defending: None,
        }))
        .with_ability(Ability::Static(StaticAbility::MaxBlockersEachCombat {
            n: 2,
        }))
}
