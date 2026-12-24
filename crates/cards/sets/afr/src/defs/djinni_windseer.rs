use crate::ids::DJINNI_WINDSEER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Djinni Windseer: Flying
// When this creature enters, roll a d20.
// 1—9 | Scry 1.
// 10—19 | Scry 2.
// 20 | Scry 3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DJINNI_WINDSEER,
        "Djinni Windseer",
        "{3}{U}",
        &["Djinn"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::when_enters(Effect::roll_die(
            20,
            vec![
                (1, 9, Effect::scry(1)),
                (10, 19, Effect::scry(2)),
                (20, 20, Effect::scry(3)),
            ],
        ))
        .with_text("When this creature enters, roll a d20."),
    )
}
