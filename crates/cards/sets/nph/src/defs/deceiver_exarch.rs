use crate::ids::DECEIVER_EXARCH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deceiver Exarch: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, choose one —
// • Untap target permanent you control.
// • Tap target permanent an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DECEIVER_EXARCH,
        "Deceiver Exarch",
        "{2}{U}",
        &["Phyrexian", "Cleric"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
                    Effect::Untap(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().opponent_controls(),
                    )],
                    Effect::Tap(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Untap target permanent you control.\n• Tap target permanent an opponent controls."),
    )
}
