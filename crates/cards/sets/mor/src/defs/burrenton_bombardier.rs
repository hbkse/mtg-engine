use crate::ids::BURRENTON_BOMBARDIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Burrenton Bombardier: Flying
// Reinforce 2—{2}{W} ({2}{W}, Discard this card: Put two +1/+1 counters on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURRENTON_BOMBARDIER,
        "Burrenton Bombardier",
        "{2}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::reinforce(Amount::Fixed(2), "{2}{W}"))
}
