use crate::helpers::*;
use crate::ids::ATARKA_WORLD_RENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Atarka, World Render: Flying, trample
// Whenever a Dragon you control attacks, it gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATARKA_WORLD_RENDER,
        "Atarka, World Render",
        "{5}{R}{G}",
        &["Dragon"],
        6,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().subtype("Dragon")),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::DoubleStrike),
        )
        .with_text(
            "Whenever a Dragon you control attacks, it gains double strike until end of turn.",
        ),
    )
}
