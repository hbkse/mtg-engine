use crate::ids::ADAPTIVE_SPORESINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Adaptive Sporesinger: Vigilance
// When this creature enters, choose one —
// • Target creature gets +2/+2 and gains vigilance until end of turn.
// • Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADAPTIVE_SPORESINGER,
        "Adaptive Sporesinger",
        "{2}{G}",
        &["Phyrexian", "Druid"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::pump(0, 2, 2),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                    ]),
                ),
                (vec![], Effect::Proliferate),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Target creature gets +2/+2 and gains vigilance until end of turn.\n• Proliferate."),
    )
}
