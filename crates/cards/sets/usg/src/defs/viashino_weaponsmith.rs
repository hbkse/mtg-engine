use crate::helpers::*;
use crate::ids::VIASHINO_WEAPONSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Viashino Weaponsmith: Whenever this creature becomes blocked by a creature, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIASHINO_WEAPONSMITH, "Viashino Weaponsmith", "{3}{R}", &["Lizard"], 2, 2)
.with_ability(Ability::triggered(becomes_blocked_by_a_creature(), vec![], Effect::pump_self(2, 2)).with_text("Whenever this creature becomes blocked by a creature, this creature gets +2/+2 until end of turn."))
}
