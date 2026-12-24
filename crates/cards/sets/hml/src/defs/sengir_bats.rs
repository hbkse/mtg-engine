use crate::helpers::*;
use crate::ids::SENGIR_BATS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Sengir Bats: Flying
// Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SENGIR_BATS,"Sengir Bats","{1}{B}{B}",&["Bat"],1,2)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature().damaged_by_source()), vec![], plus_one(Objects::This, 1)).with_text("Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."))
}
