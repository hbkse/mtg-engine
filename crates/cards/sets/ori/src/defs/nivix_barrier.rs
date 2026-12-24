use crate::ids::NIVIX_BARRIER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Defender, Flash},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nivix Barrier: Flash (You may cast this spell any time you could cast an instant.)
// Defender (This creature can't attack.)
// When this creature enters, target attacking creature gets -4/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIVIX_BARRIER,
        "Nivix Barrier",
        "{3}{U}",
        &["Illusion", "Wall"],
        0,
        4,
    )
    .with_keywords(&[Flash, Defender])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::pump(0, -4, 0),
        )
        .with_text(
            "When this creature enters, target attacking creature gets -4/-0 until end of turn.",
        ),
    )
}
