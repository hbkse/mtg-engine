use crate::ids::WORMFANG_MANTA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Wormfang Manta: Flying
// When this creature enters, you skip your next turn.
// When this creature leaves the battlefield, you take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORMFANG_MANTA,
        "Wormfang Manta",
        "{5}{U}{U}",
        &["Nightmare", "Fish", "Beast"],
        6,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::SkipTurns {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, you skip your next turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
        )
        .with_text(
            "When this creature leaves the battlefield, you take an extra turn after this one.",
        ),
    )
}
