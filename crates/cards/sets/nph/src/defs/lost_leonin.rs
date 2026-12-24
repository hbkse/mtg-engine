use crate::ids::LOST_LEONIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lost Leonin: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOST_LEONIN,
        "Lost Leonin",
        "{1}{W}",
        &["Phyrexian", "Cat", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Infect])
}
