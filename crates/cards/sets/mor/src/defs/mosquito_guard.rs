use crate::ids::MOSQUITO_GUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mosquito Guard: First strike
// Reinforce 1—{1}{W} ({1}{W}, Discard this card: Put a +1/+1 counter on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSQUITO_GUARD,
        "Mosquito Guard",
        "{W}",
        &["Kithkin", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::reinforce(Amount::Fixed(1), "{1}{W}"))
}
