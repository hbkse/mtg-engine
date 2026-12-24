use crate::ids::LAUGHING_MAD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Laughing Mad: As an additional cost to cast this spell, discard a card.
// Draw two cards.
// Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost and any additional costs. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAUGHING_MAD, "Laughing Mad", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .with_ability(Ability::flashback("{3}{R}"))
        .spell(vec![], Effect::draw(2))
}
