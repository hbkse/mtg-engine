use crate::ids::SCOUR_ALL_POSSIBILITIES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Scour All Possibilities: Scry 2, then draw a card.
// Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCOUR_ALL_POSSIBILITIES, "Scour All Possibilities", "{1}{U}")
        .spell(vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(1)]))
        .with_ability(Ability::flashback("{4}{U}"))
}
