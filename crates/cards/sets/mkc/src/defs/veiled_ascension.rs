use crate::helpers::*;
use crate::ids::VEILED_ASCENSION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Veiled Ascension: When this enchantment enters, put a flying counter on each face-down creature you control.
// Face-down creatures you control enter with a flying counter on them.
// At the beginning of your upkeep, you may cloak the top card of your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VEILED_ASCENSION, "Veiled Ascension", "{3}{W}")
        .with_ability(
            Ability::when_enters(put_counters(
                Objects::Matching(creatures_you_control().face_down(true)),
                named("flying"),
                1,
            ))
            .with_text("When this enchantment enters, put a flying counter on each face-down creature you control."),
        )
        // Rules 614.1c, 614.12: judged as it would be on the battlefield.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: creatures_you_control().face_down(true),
            counter: named("flying"),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::cloak_top(1)),
                },
            )
            .with_text("At the beginning of your upkeep, you may cloak the top card of your library."),
        )
}
