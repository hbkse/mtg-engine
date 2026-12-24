use crate::ids::GERALFS_MESSENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Geralf's Messenger: This creature enters tapped.
// When this creature enters, target opponent loses 2 life.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GERALFS_MESSENGER,
        "Geralf's Messenger",
        "{B}{B}{B}",
        &["Zombie"],
        3,
        2,
    )
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("When this creature enters, target opponent loses 2 life."),
    )
    .with_ability(Ability::undying())
}
