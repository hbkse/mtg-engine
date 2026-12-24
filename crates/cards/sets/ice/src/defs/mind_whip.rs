use crate::helpers::ice_age::unless_pays;
use crate::ids::MIND_WHIP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Mind Whip: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, that player may pay {3}. If they don't, this Aura deals 2 damage to that player and you tap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MIND_WHIP,"Mind Whip","{2}{B}{B}",ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached), vec![], unless_pays(PlayerRef::Triggering, "{3}", Effect::seq(vec![Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Fixed(2) }, Effect::Tap(Objects::Triggering)]))).with_text("At the beginning of the upkeep of enchanted creature's controller, that player may pay {3}. If they don't, this Aura deals 2 damage to that player and you tap that creature."))
}
