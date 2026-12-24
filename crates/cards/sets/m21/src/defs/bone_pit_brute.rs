use crate::ids::BONE_PIT_BRUTE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bone Pit Brute: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, target creature gets +4/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONE_PIT_BRUTE,
        "Bone Pit Brute",
        "{4}{R}{R}",
        &["Cyclops"],
        4,
        5,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 4, 0),
        )
        .with_text("When this creature enters, target creature gets +4/+0 until end of turn."),
    )
}
