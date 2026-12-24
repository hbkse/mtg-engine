use crate::ids::MONSOON;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Monsoon: At the beginning of each player's end step, tap all untapped Islands that player controls and this enchantment deals X damage to the player, where X is the number of Islands tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MONSOON,"Monsoon","{2}{R}{G}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::End, Who::Any), vec![], Effect::seq(vec![Effect::Tap(Objects::Matching(ObjectFilter::permanent().subtype("Island").tapped(false).controlled_by(ControllerFilter::TriggeringPlayer))).named("tapped"), Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::named("tapped") }])).with_text("At the beginning of each player's end step, tap all untapped Islands that player controls and this enchantment deals X damage to the player, where X is the number of Islands tapped this way."))
}
