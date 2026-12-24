use crate::helpers::*;
use crate::ids::DROWSING_TYRANNODON;
use mtg_engine_core::ability::{Keyword::Defender, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Drowsing Tyrannodon: Defender (This creature can't attack.)
// As long as you control a creature with power 4 or greater, this creature can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROWSING_TYRANNODON,
        "Drowsing Tyrannodon",
        "{1}{G}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(self_static(
        ferocious(),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
