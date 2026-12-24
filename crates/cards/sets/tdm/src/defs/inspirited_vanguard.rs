use crate::ids::INSPIRITED_VANGUARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Inspirited Vanguard: Whenever this creature enters or attacks, it endures 2. (Put two +1/+1 counters on it or create a 2/2 white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRITED_VANGUARD,
        "Inspirited Vanguard",
        "{4}{G}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::endure(Objects::This, Amount::Fixed(2)),
        )
        .with_text("Whenever this creature enters or attacks, it endures 2."),
    )
}
