use crate::ids::VENGEFUL_REAPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Vengeful Reaper: Flying, deathtouch, haste
// Foretell {1}{B} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_REAPER,
        "Vengeful Reaper",
        "{3}{B}",
        &["Angel", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch, Keyword::Haste])
    .with_ability(Ability::foretell("{1}{B}"))
}
