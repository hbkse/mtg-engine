use crate::ids::PENDRELL_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Pendrell Drake: Flying
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PENDRELL_DRAKE, "Pendrell Drake", "{3}{U}", &["Drake"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::cycling("{2}"))
}
