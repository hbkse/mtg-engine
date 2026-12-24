use crate::ids::FARBOG_BONEFLINGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Farbog Boneflinger: When this creature enters, target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FARBOG_BONEFLINGER,
        "Farbog Boneflinger",
        "{4}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -2),
        )
        .with_text("When this creature enters, target creature gets -2/-2 until end of turn."),
    )
}
