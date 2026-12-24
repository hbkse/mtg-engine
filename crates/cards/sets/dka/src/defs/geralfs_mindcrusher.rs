use crate::ids::GERALFS_MINDCRUSHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Geralf's Mindcrusher: When this creature enters, target player mills five cards.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GERALFS_MINDCRUSHER,
        "Geralf's Mindcrusher",
        "{4}{U}{U}",
        &["Zombie", "Horror"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(5),
            },
        )
        .with_text("When this creature enters, target player mills five cards."),
    )
    .with_ability(Ability::undying())
}
