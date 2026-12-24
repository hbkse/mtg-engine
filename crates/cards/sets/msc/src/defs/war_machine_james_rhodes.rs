use crate::ids::WAR_MACHINE_JAMES_RHODES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// War Machine, James Rhodes: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever War Machine attacks, tap up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_MACHINE_JAMES_RHODES,
        "War Machine, James Rhodes",
        "{3}{W/U}",
        &["Human", "Hero"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().optional()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever War Machine attacks, tap up to one target creature."),
    )
}
