use crate::ids::UNENDING_WHISPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Unending Whisper: Draw a card.
// Harmonize {5}{U} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNENDING_WHISPER, "Unending Whisper", "{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::harmonize("{5}{U}"))
}
