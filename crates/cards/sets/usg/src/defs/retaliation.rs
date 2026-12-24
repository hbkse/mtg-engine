use crate::helpers::*;
use crate::ids::RETALIATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Retaliation: Creatures you control have "Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RETALIATION, "Retaliation", "{2}{G}")
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: creatures_you_control(), ability: Box::new(Ability::triggered(becomes_blocked_by_a_creature(), vec![], Effect::pump_self(1, 1)).with_text("Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn.")) }))
}
