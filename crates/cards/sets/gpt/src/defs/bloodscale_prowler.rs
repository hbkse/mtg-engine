use crate::ids::BLOODSCALE_PROWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Bloodscale Prowler: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODSCALE_PROWLER,
        "Bloodscale Prowler",
        "{2}{R}",
        &["Lizard", "Warrior"],
        3,
        1,
    )
    .with_ability(Ability::bloodthirst(1))
}
