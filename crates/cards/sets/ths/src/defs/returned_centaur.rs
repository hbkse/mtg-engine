use crate::ids::RETURNED_CENTAUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Returned Centaur: When this creature enters, target player mills four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RETURNED_CENTAUR,
        "Returned Centaur",
        "{3}{B}",
        &["Zombie", "Centaur"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
        .with_text("When this creature enters, target player mills four cards."),
    )
}
