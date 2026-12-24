use crate::helpers::*;
use crate::ids::RITE_OF_PASSAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Rite of Passage: Whenever a creature you control is dealt damage, put a +1/+1 counter on it. (It must survive the damage to get the counter.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RITE_OF_PASSAGE, "Rite of Passage", "{2}{G}")
.with_ability(Ability::triggered(Trigger::dealt_damage(creatures_you_control()), vec![], plus_one_counter_on(Objects::Triggering)).with_text("Whenever a creature you control is dealt damage, put a +1/+1 counter on it. (It must survive the damage to get the counter.)"))
}
