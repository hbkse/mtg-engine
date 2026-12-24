use crate::ids::FERVENT_CATHAR;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Fervent Cathar: Haste
// When this creature enters, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERVENT_CATHAR,
        "Fervent Cathar",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When this creature enters, target creature can't block this turn."),
    )
}
