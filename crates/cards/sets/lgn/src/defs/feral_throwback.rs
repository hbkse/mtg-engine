use crate::ids::FERAL_THROWBACK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Feral Throwback: Amplify 2 (As this creature enters, put two +1/+1 counters on it for each Beast card you reveal in your hand.)
// Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERAL_THROWBACK,
        "Feral Throwback",
        "{4}{G}{G}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(Ability::amplify(2))
    .with_ability(Ability::provoke())
}
