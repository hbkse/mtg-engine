use crate::helpers::*;
use crate::ids::COLONEL_AUTUMN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Colonel Autumn: Lifelink
// Exploit (When this creature enters, you may sacrifice a creature.)
// Other legendary creatures you control have exploit.
// Whenever a creature you control exploits a creature, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COLONEL_AUTUMN, "Colonel Autumn", "{1}{W}{B}", &["Human", "Soldier"], 2, 3).legendary().with_keywords(&[Keyword::Lifelink]).with_ability(Ability::exploit()).with_ability(have(creatures_you_control().supertype(Supertype::Legendary).other(), Ability::exploit())).with_ability(Ability::triggered(Trigger::creature_exploits(creatures_you_control(), ObjectFilter::creature()), vec![], plus_one_counter_on(Objects::Matching(creatures_you_control()))).with_text("Whenever a creature you control exploits a creature, put a +1/+1 counter on each creature you control."))
}
