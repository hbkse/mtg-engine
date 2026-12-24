use crate::helpers::*;
use crate::ids::THRABEN_SENTRY_THRABEN_MILITIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Thraben Sentry: Vigilance
// Whenever another creature you control dies, you may transform this creature.
// // Thraben Militia: Trample
pub fn card() -> CardDefinition {
    let militia = CardDefinition::creature(
        THRABEN_SENTRY_THRABEN_MILITIA,
        "Thraben Militia",
        "",
        &["Human", "Soldier"],
        5,
        4,
    )
    .with_color_indicator(&[Color::White])
    .with_keywords(&[Keyword::Trample]);
    CardDefinition::creature(
        THRABEN_SENTRY_THRABEN_MILITIA,
        "Thraben Sentry",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Transform(Objects::This)),
            },
        )
        .with_text("Whenever another creature you control dies, you may transform this creature."),
    )
    .with_back_face(militia)
}
