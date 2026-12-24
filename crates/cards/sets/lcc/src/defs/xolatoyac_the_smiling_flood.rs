use crate::helpers::*;
use crate::ids::XOLATOYAC_THE_SMILING_FLOOD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Xolatoyac, the Smiling Flood: Whenever Xolatoyac enters or attacks, put a flood counter on target land. That land is an Island in addition to its other types for as long as it has a flood counter on it.
// At the beginning of your end step, untap each permanent you control with a counter on it.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with(Predicate::Type(vec![CardType::Land]));
    CardDefinition::creature(
        XOLATOYAC_THE_SMILING_FLOOD,
        "Xolatoyac, the Smiling Flood",
        "{4}{G}{U}",
        &["Salamander", "Serpent"],
        6,
        6,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(land())],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("flood"), 1),
                // Rule 611.2b: over once it has no flood counter; rule 305.6
                // gives it the Island's mana ability.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().with_counter(named("flood")),
                    },
                    effect: Box::new(Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Island".to_string()],
                            ..Default::default()
                        }),
                        // `ForAsLongAs` replaces the "until end of turn"
                        // duration with its own.
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("Whenever Xolatoyac enters or attacks, put a flood counter on target land. That land is an Island in addition to its other types for as long as it has a flood counter on it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::permanent().you_control().with_any_counter(),
            )),
        )
        .with_text("At the beginning of your end step, untap each permanent you control with a counter on it."),
    )
}
