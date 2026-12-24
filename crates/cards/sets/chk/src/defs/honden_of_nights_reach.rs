use crate::helpers::*;
use crate::ids::HONDEN_OF_NIGHTS_REACH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Honden of Night's Reach: At the beginning of your upkeep, target opponent discards a card for each Shrine you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HONDEN_OF_NIGHTS_REACH, "Honden of Night's Reach", "{3}{B}")
.with_subtypes(&["Shrine"])
.legendary()
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::opponent()], Effect::Discard { player: PlayerRef::Target(0), count: Some(shrines_you_control()) }).with_text("At the beginning of your upkeep, target opponent discards a card for each Shrine you control."))
}
