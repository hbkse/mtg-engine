use crate::helpers::*;
use crate::ids::SOUL_OF_MAGMA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Soul of Magma: Whenever you cast a Spirit or Arcane spell, this creature deals 1 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOUL_OF_MAGMA, "Soul of Magma", "{3}{R}{R}", &["Spirit"], 2, 2)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::creature()], Effect::damage(1, 0)).with_text("Whenever you cast a Spirit or Arcane spell, this creature deals 1 damage to target creature."))
}
