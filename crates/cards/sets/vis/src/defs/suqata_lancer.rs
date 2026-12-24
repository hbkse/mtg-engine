use crate::ids::SUQATA_LANCER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Suq'Ata Lancer: Haste
// Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUQATA_LANCER,
        "Suq'Ata Lancer",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::flanking())
}
