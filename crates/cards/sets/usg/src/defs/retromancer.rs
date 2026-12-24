use crate::ids::RETROMANCER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Retromancer: Whenever this creature becomes the target of a spell or ability, this creature deals 3 damage to that spell or ability's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RETROMANCER, "Retromancer", "{2}{R}{R}", &["Lizard", "Shaman"], 3, 3)
.with_ability(Ability::triggered(Trigger::targeted(ObjectFilter::attached_self(), Who::Any), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Fixed(3) }).with_text("Whenever this creature becomes the target of a spell or ability, this creature deals 3 damage to that spell or ability's controller."))
}
