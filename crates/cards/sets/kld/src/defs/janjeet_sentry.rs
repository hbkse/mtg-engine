use crate::helpers::*;
use crate::ids::JANJEET_SENTRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Janjeet Sentry: When this creature enters, you get {E}{E} (two energy counters).
// {T}, Pay {E}{E}: You may tap or untap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JANJEET_SENTRY,
        "Janjeet Sentry",
        "{2}{U}",
        &["Vedalken", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayEnergy(2)],
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{T}, Pay {E}{E}: You may tap or untap target artifact or creature."),
    )
}
