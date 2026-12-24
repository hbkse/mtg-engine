use crate::ids::AFFA_GUARD_HOUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Affa Guard Hound: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, target creature gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AFFA_GUARD_HOUND,
        "Affa Guard Hound",
        "{2}{W}",
        &["Dog"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 0, 3),
        )
        .with_text("When this creature enters, target creature gets +0/+3 until end of turn."),
    )
}
