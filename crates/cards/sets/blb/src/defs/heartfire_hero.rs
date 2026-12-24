use crate::helpers::*;
use crate::ids::HEARTFIRE_HERO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};

// Heartfire Hero: Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, put a +1/+1 counter on it.
// When this creature dies, it deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTFIRE_HERO,
        "Heartfire Hero",
        "{R}",
        &["Mouse", "Soldier"],
        1,
        1,
    )
    .with_ability(valiant(
        vec![],
        plus_one_counter(Objects::This),
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, put a +1/+1 counter on it.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Its power includes the counters.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, it deals damage equal to its power to each opponent."),
    )
}
