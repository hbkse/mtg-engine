use crate::helpers::*;
use crate::ids::NESTING_GROUNDS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nesting Grounds: {T}: Add {C}.
// {1}, {T}: Move a counter from target permanent you control onto a second target permanent. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(NESTING_GROUNDS, "Nesting Grounds")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}"), Cost::Tap],
                vec![
                    TargetSpec::object(ObjectFilter::permanent().you_control()),
                    TargetSpec::object(ObjectFilter::permanent().other_than_target(0))
                        .separate_word(),
                ],
                // Rules 122.5 / 608.2d: a counter of any kind, chosen as it
                // resolves.
                Effect::MoveCounters {
                    from: Objects::Target(0),
                    to: Objects::Target(1),
                    counter: None,
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("{1}, {T}: Move a counter from target permanent you control onto a second target permanent. Activate only as a sorcery."),
        )
}
