use crate::ids::WHISPERS_OF_THE_MUSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Whispers of the Muse: Buyback {5} (You may pay an additional {5} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHISPERS_OF_THE_MUSE, "Whispers of the Muse", "{U}")
        .with_ability(Ability::buyback("{5}"))
        .spell(vec![], Effect::draw(1))
}
