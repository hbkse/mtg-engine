use crate::ids::GOBLIN_BRAWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goblin Brawler: First strike
// This creature can't be equipped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BRAWLER,
        "Goblin Brawler",
        "{2}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeEquipped,
    }))
}
