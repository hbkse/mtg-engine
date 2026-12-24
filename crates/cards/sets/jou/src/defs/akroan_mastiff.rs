use crate::helpers::*;
use crate::ids::AKROAN_MASTIFF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Akroan Mastiff: {W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKROAN_MASTIFF, "Akroan Mastiff", "{3}{W}", &["Dog"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{W}, {T}: Tap target creature."),
        )
}
