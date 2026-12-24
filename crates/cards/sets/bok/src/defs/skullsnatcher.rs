use crate::ids::SKULLSNATCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Skullsnatcher: Ninjutsu {B} ({B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, exile up to two target cards from that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKULLSNATCHER, "Skullsnatcher", "{1}{B}", &["Rat", "Ninja"], 2, 1)
.with_ability(Ability::ninjutsu("{B}"))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TriggeringPlayer)).up_to(Amount::Fixed(2))], Effect::exile(Objects::EachTarget)).with_text("Whenever this creature deals combat damage to a player, exile up to two target cards from that player's graveyard."))
}
