use crate::helpers::*;
use crate::ids::CEPHALID_COLISEUM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Cephalid Coliseum: {T}: Add {U}. This land deals 1 damage to you.
// Threshold — {U}, {T}, Sacrifice this land: Target player draws three cards, then discards three cards. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(CEPHALID_COLISEUM, "Cephalid Coliseum")
    .with_ability(painful_mana(ManaType::Blue))
    .with_ability(threshold_activated(vec![mana("{U}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::player()], player_draws_then_discards(PlayerRef::Target(0), 3, 3)).with_text("Threshold — {U}, {T}, Sacrifice this land: Target player draws three cards, then discards three cards. Activate only if there are seven or more cards in your graveyard."))
}
