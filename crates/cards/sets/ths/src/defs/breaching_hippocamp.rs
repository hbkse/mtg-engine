use crate::helpers::*;
use crate::ids::BREACHING_HIPPOCAMP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Breaching Hippocamp: Flash
// When this creature enters, untap another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREACHING_HIPPOCAMP,
        "Breaching Hippocamp",
        "{3}{U}",
        &["Horse", "Fish"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("When this creature enters, untap another target creature you control."),
    )
}
