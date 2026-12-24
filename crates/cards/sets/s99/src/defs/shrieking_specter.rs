use crate::helpers::*;
use crate::ids::SHRIEKING_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Shrieking Specter: Flying
// Whenever this creature attacks, defending player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRIEKING_SPECTER,
        "Shrieking Specter",
        "{5}{B}",
        &["Specter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(discard_for(1, PlayerRef::DefendingPlayer))
            .with_text("Whenever this creature attacks, defending player discards a card."),
    )
}
