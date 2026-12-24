use crate::helpers::*;
use crate::ids::THIEF_OF_HOPE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Thief of Hope: Whenever you cast a Spirit or Arcane spell, target opponent loses 1 life and you gain 1 life.
// Soulshift 2 (When this creature dies, you may return target Spirit card with mana value 2 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THIEF_OF_HOPE, "Thief of Hope", "{2}{B}", &["Spirit"], 2, 2)
.with_ability(Ability::soulshift(2))
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::opponent()], Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)])).with_text("Whenever you cast a Spirit or Arcane spell, target opponent loses 1 life and you gain 1 life."))
}
