use crate::ids::KEENING_BANSHEE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Keening Banshee: Flying
// When this creature enters, target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEENING_BANSHEE,
        "Keening Banshee",
        "{2}{B}{B}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -2),
        )
        .with_text("When this creature enters, target creature gets -2/-2 until end of turn."),
    )
}
