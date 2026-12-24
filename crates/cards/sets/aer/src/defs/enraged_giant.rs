use crate::ids::ENRAGED_GIANT;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Trample},
};
use mtg_engine_core::card::CardDefinition;

// Enraged Giant: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENRAGED_GIANT, "Enraged Giant", "{5}{R}", &["Giant"], 4, 4)
        .with_ability(Ability::improvise())
        .with_keywords(&[Trample, Haste])
}
