use crate::ids::CROOKCLAW_TRANSMUTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Crookclaw Transmuter: Flash
// Flying
// When this creature enters, switch target creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROOKCLAW_TRANSMUTER,
        "Crookclaw Transmuter",
        "{3}{U}",
        &["Bird", "Wizard"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::SwitchPowerToughness,
            ),
        )
        .with_text("When this creature enters, switch target creature's power and toughness until end of turn."),
    )
}
