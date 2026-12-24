use crate::ids::AUGURY_RAVEN;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Augury Raven: Flying
// Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AUGURY_RAVEN, "Augury Raven", "{3}{U}", &["Bird"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(Ability::foretell("{1}{U}"))
}
