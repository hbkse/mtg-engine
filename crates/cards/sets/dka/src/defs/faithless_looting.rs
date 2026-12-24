use crate::helpers::*;
use crate::ids::FAITHLESS_LOOTING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Faithless Looting: Draw two cards, then discard two cards.
// Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FAITHLESS_LOOTING, "Faithless Looting", "{R}")
        .with_ability(Ability::flashback("{2}{R}"))
        .spell(vec![], Effect::seq(vec![Effect::draw(2), discard(2)]))
}
