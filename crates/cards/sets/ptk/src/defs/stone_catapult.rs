use crate::helpers::*;
use crate::ids::STONE_CATAPULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stone Catapult: {T}: Destroy target tapped nonblack creature. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STONE_CATAPULT, "Stone Catapult", "{4}{B}", &["Human", "Soldier"], 1, 2).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().not_color(Color::Black).tapped(true))], Effect::Destroy(Objects::Target(0)))).with_text("{T}: Destroy target tapped nonblack creature. Activate only during your turn, before attackers are declared."))
}
