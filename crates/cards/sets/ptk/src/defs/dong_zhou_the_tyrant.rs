use crate::helpers::*;
use crate::ids::DONG_ZHOU_THE_TYRANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Dong Zhou, the Tyrant: When Dong Zhou enters, target creature an opponent controls deals damage equal to its power to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DONG_ZHOU_THE_TYRANT, "Dong Zhou, the Tyrant", "{4}{R}", &["Human", "Soldier"], 3, 3).legendary().with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature().opponent_controls()], deals_its(0, DamageTo::Players(PlayerRef::ControllerOfTarget(0)), Quantity::Power)).with_text("When Dong Zhou enters, target creature an opponent controls deals damage equal to its power to that player."))
}
