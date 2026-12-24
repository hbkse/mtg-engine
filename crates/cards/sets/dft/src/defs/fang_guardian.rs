use crate::helpers::*;
use crate::ids::FANG_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fang Guardian: Flash
// When this creature enters, another target creature or Vehicle you control gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANG_GUARDIAN,
        "Fang Guardian",
        "{3}{G}",
        &["Ape", "Druid"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_vehicle().you_control().other())],
            Effect::pump(0, 2, 2),
        )
        .with_text("When this creature enters, another target creature or Vehicle you control gets +2/+2 until end of turn."),
    )
}
