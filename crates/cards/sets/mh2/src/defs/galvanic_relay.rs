use crate::helpers::*;
use crate::ids::GALVANIC_RELAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Galvanic Relay: Exile the top card of your library. During your next turn, you may play that card.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GALVANIC_RELAY, "Galvanic Relay", "{2}{R}")
        .spell(vec![], may_play_top(1, None, PlayUntil::DuringYourNextTurn))
        .with_ability(Ability::storm())
}
