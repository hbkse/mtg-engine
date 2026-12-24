use crate::helpers::*;
use crate::ids::OKIBA_GANG_SHINOBI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Okiba-Gang Shinobi: Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, that player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OKIBA_GANG_SHINOBI, "Okiba-Gang Shinobi", "{3}{B}{B}", &["Rat", "Ninja"], 3, 2)
.with_ability(Ability::ninjutsu("{3}{B}"))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], discard_for(2, PlayerRef::Triggering)).with_text("Whenever this creature deals combat damage to a player, that player discards two cards."))
}
