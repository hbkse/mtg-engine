use crate::helpers::*;
use crate::ids::AVEN_MIMEOMANCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aven Mimeomancer: Flying
// At the beginning of your upkeep, you may put a feather counter on target creature. If you do, that creature has base power and toughness 3/1 and has flying for as long as it has a feather counter on it.
pub fn card() -> CardDefinition {
    let feather = || CounterKind::Named("feather".into());
    CardDefinition::creature(
        AVEN_MIMEOMANCER,
        "Aven Mimeomancer",
        "{1}{W}{U}",
        &["Bird", "Wizard"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    put_counters(Objects::Target(0), feather(), 1),
                    // Rule 611.2b: for as long as it has a feather counter on it.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().with_counter(feather()),
                        },
                        effect: Box::new(Effect::until_end_of_turn(
                            Objects::Target(0),
                            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                set_base_pt: Some((3, 1)),
                                add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                                ..Default::default()
                            }),
                        )),
                    },
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may put a feather counter on target creature. If you do, that creature has base power and toughness 3/1 and has flying for as long as it has a feather counter on it."),
    )
}
