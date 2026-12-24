use crate::ids::FLESH_REAVER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Flesh Reaver: Whenever this creature deals damage to a creature or opponent, this creature deals that much damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLESH_REAVER, "Flesh Reaver", "{1}{B}", &["Phyrexian", "Horror"], 4, 4)
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Creature), Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Player(Who::Opponent))]), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Controller), amount: Amount::EventAmount }).with_text("Whenever this creature deals damage to a creature or opponent, this creature deals that much damage to you."))
}
