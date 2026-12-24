use crate::ids::RIOT_PIKER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Riot Piker: First strike (This creature deals combat damage before creatures without first strike.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIOT_PIKER,
        "Riot Piker",
        "{1}{R}",
        &["Goblin", "Berserker"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
