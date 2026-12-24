use crate::ids::GHOR_CLAN_SAVAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ghor-Clan Savage: Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOR_CLAN_SAVAGE,
        "Ghor-Clan Savage",
        "{3}{G}{G}",
        &["Centaur", "Berserker"],
        2,
        3,
    )
    .with_ability(Ability::bloodthirst(3))
}
