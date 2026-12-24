use crate::ids::SPIDER_MAN_WEB_SPINNER;
use mtg_engine_core::ability::Keyword::{DoubleStrike, Haste};
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spider-Man, Web-Spinner: Double strike
// Haste
// Whenever Spider-Man attacks, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_WEB_SPINNER,
        "Spider-Man, Web-Spinner",
        "{3}{R}",
        &["Spider", "Human", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[DoubleStrike, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever Spider-Man attacks, target creature can't block this turn."),
    )
}
