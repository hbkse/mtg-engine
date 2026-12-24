use crate::ids::MISTBLADE_SHINOBI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Mistblade Shinobi: Ninjutsu {U} ({U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, you may return target creature that player controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTBLADE_SHINOBI, "Mistblade Shinobi", "{2}{U}", &["Human", "Ninja"], 1, 1)
.with_ability(Ability::ninjutsu("{U}"))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::object(ObjectFilter::creature().triggering_player_controls())], Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::Target(0))) }).with_text("Whenever this creature deals combat damage to a player, you may return target creature that player controls to its owner's hand."))
}
