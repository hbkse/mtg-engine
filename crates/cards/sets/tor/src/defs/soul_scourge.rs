use crate::helpers::*;
use crate::ids::SOUL_SCOURGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Soul Scourge: Flying
// When this creature enters, target player loses 3 life.
// When this creature leaves the battlefield, that player gains 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_SCOURGE,
        "Soul Scourge",
        "{4}{B}",
        &["Nightmare", "Horror"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            lose(3, PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, target player loses 3 life."),
    )
    // Rule 607.2: "that player" is the target of the ability above, resolved
    // or not.
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::LastTargeted,
                amount: Amount::Fixed(3),
            },
        )
        .with_text("When this creature leaves the battlefield, that player gains 3 life."),
    )
}
