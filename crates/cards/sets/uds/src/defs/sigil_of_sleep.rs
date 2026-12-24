use crate::ids::SIGIL_OF_SLEEP;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Sigil of Sleep: Enchant creature
// Whenever enchanted creature deals damage to a player, return target creature that player controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SIGIL_OF_SLEEP, "Sigil of Sleep", "{U}", ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached(), None, DamageRecipient::Player(Who::Any)), vec![TargetSpec::object(ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer))], Effect::ReturnToHand(Objects::Target(0))).with_text("Whenever enchanted creature deals damage to a player, return target creature that player controls to its owner's hand."))
}
