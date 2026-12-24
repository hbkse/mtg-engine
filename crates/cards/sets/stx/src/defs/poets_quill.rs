use crate::ids::POETS_QUILL;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Poet's Quill: When this Equipment enters, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
// Equipped creature gets +1/+1 and has lifelink.
// Equip {1}{B}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(POETS_QUILL, "Poet's Quill", "{1}{B}", "{1}{B}")
        .with_ability(
            Ability::when_enters(Effect::learn()).with_text("When this Equipment enters, learn."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
