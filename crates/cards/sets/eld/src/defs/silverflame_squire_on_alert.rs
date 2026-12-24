use crate::ids::SILVERFLAME_SQUIRE_ON_ALERT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Silverflame Squire:
// // On Alert: Target creature gets +2/+2 until end of turn. Untap it. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERFLAME_SQUIRE_ON_ALERT,
        "Silverflame Squire",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_adventure(
        CardDefinition::instant(SILVERFLAME_SQUIRE_ON_ALERT, "On Alert", "{2}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 2),
                    Effect::Untap(Objects::Target(0)),
                ]),
            ),
    )
}
