use crate::helpers::*;
use crate::ids::SIMIC_FLUXMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Simic Fluxmage: Evolve
// {1}{U}, {T}: Move a +1/+1 counter from this creature onto target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIC_FLUXMAGE,
        "Simic Fluxmage",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::evolve())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::MoveCounters {
                from: Objects::This,
                to: Objects::Target(0),
                counter: Some(CounterKind::PlusOnePlusOne),
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("{1}{U}, {T}: Move a +1/+1 counter from this creature onto target creature."),
    )
}
