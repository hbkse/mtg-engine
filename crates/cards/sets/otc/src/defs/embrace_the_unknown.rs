use crate::helpers::*;
use crate::ids::EMBRACE_THE_UNKNOWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Embrace the Unknown: Exile the top two cards of your library. Until the end of your next turn, you may play those cards.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMBRACE_THE_UNKNOWN, "Embrace the Unknown", "{2}{R}")
        .with_ability(Ability::retrace())
        .spell(vec![], may_play_top(2, None, PlayUntil::EndOfYourNextTurn))
}
