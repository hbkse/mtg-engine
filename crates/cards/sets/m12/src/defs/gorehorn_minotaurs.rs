use crate::ids::GOREHORN_MINOTAURS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Gorehorn Minotaurs: Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOREHORN_MINOTAURS,
        "Gorehorn Minotaurs",
        "{2}{R}{R}",
        &["Minotaur", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::bloodthirst(2))
}
