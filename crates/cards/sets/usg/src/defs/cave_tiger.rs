use crate::helpers::*;
use crate::ids::CAVE_TIGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cave Tiger: Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAVE_TIGER, "Cave Tiger", "{2}{G}", &["Cat"], 2, 2)
.with_ability(Ability::triggered(becomes_blocked_by_a_creature(), vec![], Effect::pump_self(1, 1)).with_text("Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn."))
}
