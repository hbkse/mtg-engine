use crate::ids::DJINN_OF_INFINITE_DECEITS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Djinn of Infinite Deceits: Flying
// {T}: Exchange control of two target nonlegendary creatures. You can't activate this ability during combat.
pub fn card() -> CardDefinition {
    let nonlegendary =
        || TargetSpec::object(ObjectFilter::creature().not_supertype(Supertype::Legendary));
    CardDefinition::creature(
        DJINN_OF_INFINITE_DECEITS,
        "Djinn of Infinite Deceits",
        "{4}{U}{U}",
        &["Djinn"],
        2,
        7,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Not(Box::new(Condition::DuringCombat {
                before_blockers: false,
            }))),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![nonlegendary(), nonlegendary()],
                // Rule 701.12a: with only one of them still a legal target,
                // nothing is exchanged.
                Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
        })
        .with_text("{T}: Exchange control of two target nonlegendary creatures. You can't activate this ability during combat."),
    )
}
