use crate::ids::FRIENDLY_GHOST;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Friendly Ghost: Flying
// When this creature enters, target creature gets +2/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRIENDLY_GHOST,
        "Friendly Ghost",
        "{3}{W}",
        &["Spirit"],
        2,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 4),
        )
        .with_text("When this creature enters, target creature gets +2/+4 until end of turn."),
    )
}
