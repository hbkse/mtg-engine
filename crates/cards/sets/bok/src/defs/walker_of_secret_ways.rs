use crate::helpers::*;
use crate::ids::WALKER_OF_SECRET_WAYS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::ActivatedAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Walker of Secret Ways: Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, look at that player's hand.
// {1}{U}: Return target Ninja you control to its owner's hand. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALKER_OF_SECRET_WAYS, "Walker of Secret Ways", "{2}{U}", &["Human", "Ninja"], 1, 2)
.with_ability(Ability::ninjutsu("{1}{U}"))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::LookAt { what: Objects::Matching(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer)), player: PlayerRef::Controller }).with_text("Whenever this creature deals combat damage to a player, look at that player's hand."))
.with_ability(Ability::Activated(ActivatedAbility { condition: Some(Condition::YourTurn), ..ActivatedAbility::new(vec![mana("{1}{U}")], vec![TargetSpec::object(ObjectFilter::permanent().subtype("Ninja").you_control())], Effect::ReturnToHand(Objects::Target(0))) }).with_text("{1}{U}: Return target Ninja you control to its owner's hand. Activate only during your turn."))
}
