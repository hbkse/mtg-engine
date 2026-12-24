use crate::helpers::*;
use crate::ids::CABAL_INQUISITOR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cabal Inquisitor: Threshold — {1}{B}, {T}, Exile two cards from your graveyard: Target player discards a card. Activate only as a sorcery and only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CABAL_INQUISITOR, "Cabal Inquisitor", "{1}{B}", &["Human", "Minion"], 1, 1)
    .with_ability(threshold_activated(vec![mana("{1}{B}"), Cost::Tap, Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 2)], vec![TargetSpec::player()], discard_for(1, PlayerRef::Target(0))).activate_only_as_sorcery().with_text("Threshold — {1}{B}, {T}, Exile two cards from your graveyard: Target player discards a card. Activate only as a sorcery and only if there are seven or more cards in your graveyard."))
}
