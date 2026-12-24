use crate::helpers::*;
use crate::ids::STEAM_CATAPULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Steam Catapult: {T}: Destroy target tapped creature. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEAM_CATAPULT, "Steam Catapult", "{3}{W}{W}", &["Human", "Soldier"], 2, 3).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().tapped(true))], Effect::Destroy(Objects::Target(0)))).with_text("{T}: Destroy target tapped creature. Activate only during your turn, before attackers are declared."))
}
