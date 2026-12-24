use crate::ids::FORTRESS_KIN_GUARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Fortress Kin-Guard: When this creature enters, it endures 1. (Put a +1/+1 counter on it or create a 1/1 white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORTRESS_KIN_GUARD,
        "Fortress Kin-Guard",
        "{1}{W}",
        &["Dog", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::endure(Objects::This, Amount::Fixed(1)),
        )
        .with_text("When this creature enters, it endures 1."),
    )
}
