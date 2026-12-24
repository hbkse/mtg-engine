use crate::ids::SCAB_CLAN_MAULER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Scab-Clan Mauler: Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1 counters on it.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAB_CLAN_MAULER,
        "Scab-Clan Mauler",
        "{R}{G}",
        &["Human", "Berserker"],
        1,
        1,
    )
    .with_ability(Ability::bloodthirst(2))
    .with_keywords(&[Keyword::Trample])
}
