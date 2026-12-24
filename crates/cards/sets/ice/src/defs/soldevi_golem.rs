use crate::helpers::ice_age::doesnt_untap;
use crate::ids::SOLDEVI_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soldevi Golem: This creature doesn't untap during your untap step.
// At the beginning of your upkeep, you may untap target tapped creature an opponent controls. If you do, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOLDEVI_GOLEM,"Soldevi Golem","{4}",&["Golem"],5,3).also_type(CardType::Artifact)
.with_ability(doesnt_untap(ObjectFilter::attached_self()))
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::object(ObjectFilter::creature().tapped(true).opponent_controls())], Effect::Optional { effect: Box::new(Effect::seq(vec![Effect::Untap(Objects::Target(0)), Effect::Untap(Objects::This)])) }).with_text("At the beginning of your upkeep, you may untap target tapped creature an opponent controls. If you do, untap this creature."))
}
