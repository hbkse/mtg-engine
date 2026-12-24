use crate::ids::DUELING_GROUNDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Dueling Grounds: No more than one creature can attack each combat.
// No more than one creature can block each combat.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DUELING_GROUNDS, "Dueling Grounds", "{1}{G}{W}")
        .with_ability(Ability::Static(StaticAbility::MaxAttackersEachCombat {
            n: 1,
            defending: None,
        }))
        .with_ability(Ability::Static(StaticAbility::MaxBlockersEachCombat {
            n: 1,
        }))
}
