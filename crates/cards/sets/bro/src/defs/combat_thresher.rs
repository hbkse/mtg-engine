use crate::ids::COMBAT_THRESHER;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Combat Thresher: Prototype {2}{W} — 1/1 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Double strike
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMBAT_THRESHER,
        "Combat Thresher",
        "{7}",
        &["Construct"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{2}{W}", 1, 1)
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
