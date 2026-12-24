use crate::ids::JOLRAELS_CENTAUR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Jolrael's Centaur: Shroud (This creature can't be the target of spells or abilities.)
// Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOLRAELS_CENTAUR,
        "Jolrael's Centaur",
        "{1}{G}{G}",
        &["Centaur", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Shroud])
    .with_ability(Ability::flanking())
}
