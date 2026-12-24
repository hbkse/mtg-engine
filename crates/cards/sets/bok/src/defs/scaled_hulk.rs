use crate::helpers::*;
use crate::ids::SCALED_HULK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scaled Hulk: Whenever you cast a Spirit or Arcane spell, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCALED_HULK, "Scaled Hulk", "{5}{G}", &["Spirit"], 4, 4)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::pump_self(2, 2)).with_text("Whenever you cast a Spirit or Arcane spell, this creature gets +2/+2 until end of turn."))
}
