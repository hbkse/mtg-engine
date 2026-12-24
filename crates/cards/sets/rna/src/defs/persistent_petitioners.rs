use crate::helpers::*;
use crate::ids::PERSISTENT_PETITIONERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Persistent Petitioners: {1}, {T}: Target player mills a card.
// Tap four untapped Advisors you control: Target player mills twelve cards.
// A deck can have any number of cards named Persistent Petitioners.
pub fn card() -> CardDefinition {
    let mill = |n: i32| Effect::Mill {
        player: PlayerRef::Target(0),
        count: Amount::Fixed(n),
    };
    CardDefinition::creature(
        PERSISTENT_PETITIONERS,
        "Persistent Petitioners",
        "{1}{U}",
        &["Human", "Advisor"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::player()],
            mill(1),
        )
        .with_text("{1}, {T}: Target player mills a card."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent()
                    .subtype("Advisor")
                    .you_control()
                    .tapped(false),
                4,
            )],
            vec![TargetSpec::player()],
            mill(12),
        )
        .with_text("Tap four untapped Advisors you control: Target player mills twelve cards."),
    )
}
