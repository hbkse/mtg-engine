use crate::ids::RASHKA_THE_SLAYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Rashka the Slayer: Reach (This creature can block creatures with flying.)
// Whenever Rashka blocks one or more black creatures, Rashka gets +1/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RASHKA_THE_SLAYER,"Rashka the Slayer","{3}{W}{W}",&["Human","Archer"],3,3).legendary()
.with_keywords(&[Keyword::Reach])
.with_ability(Ability::triggered(Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: Some(ObjectFilter::creature().color(Color::Black)) }, vec![], Effect::pump_self(1, 2)).with_text("Whenever Rashka blocks one or more black creatures, Rashka gets +1/+2 until end of turn."))
}
