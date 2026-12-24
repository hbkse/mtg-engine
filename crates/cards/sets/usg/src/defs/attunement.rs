use crate::helpers::*;
use crate::ids::ATTUNEMENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Attunement: Return this enchantment to its owner's hand: Draw three cards, then discard four cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ATTUNEMENT, "Attunement", "{2}{U}")
.with_ability(Ability::activated(vec![Cost::ReturnThisToHand], vec![], Effect::seq(vec![Effect::draw(3), discard(4)])).with_text("Return this enchantment to its owner's hand: Draw three cards, then discard four cards."))
}
