use crate::helpers::*;
use crate::ids::KAMI_OF_THE_HUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kami of the Hunt: Whenever you cast a Spirit or Arcane spell, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAMI_OF_THE_HUNT, "Kami of the Hunt", "{2}{G}", &["Spirit"], 2, 2)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::pump_self(1, 1)).with_text("Whenever you cast a Spirit or Arcane spell, this creature gets +1/+1 until end of turn."))
}
