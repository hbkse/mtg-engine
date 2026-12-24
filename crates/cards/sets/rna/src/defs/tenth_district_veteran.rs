use crate::helpers::*;
use crate::ids::TENTH_DISTRICT_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tenth District Veteran: Vigilance
// Whenever this creature attacks, untap another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENTH_DISTRICT_VETERAN,
        "Tenth District Veteran",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, untap another target creature you control."),
    )
}
