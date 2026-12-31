use crate::helpers::*;
use crate::ids::SPELLBOOK_SEEKER_CAREFUL_STUDY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Spellbook Seeker: Flying
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Careful Study: Draw two cards, then discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLBOOK_SEEKER_CAREFUL_STUDY,
        "Spellbook Seeker",
        "{3}{U}",
        &["Bird", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(SPELLBOOK_SEEKER_CAREFUL_STUDY, "Careful Study", "{U}")
            .spell(vec![], draw_then_discard(2, 2)),
    )
}
