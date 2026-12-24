use crate::ids::KREE_COMMANDOS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Kree Commandos: Flying, vigilance
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KREE_COMMANDOS,
        "Kree Commandos",
        "{2}{W}",
        &["Kree", "Soldier", "Villain"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::prowess())
}
