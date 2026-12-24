use crate::ids::SYNTHESIZER_LABSHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Synthesizer Labship: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 9+.)
// 2+ | At the beginning of combat on your turn, up to one other target artifact you control becomes an artifact creature with base power and toughness 2/2 and gains flying until end of turn.
// 9+ | Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SYNTHESIZER_LABSHIP, "Synthesizer Labship", "{U}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 4)
        .with_ability(Ability::station())
        .station_symbol(
            2,
            vec![Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(Artifact)
                        .you_control()
                        .other(),
                )
                .optional()],
                // Rule 205.1b: "becomes an artifact creature" keeps its
                // other types and subtypes.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![Artifact, Creature],
                        set_base_pt: Some((2, 2)),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("At the beginning of combat on your turn, up to one other target artifact you control becomes an artifact creature with base power and toughness 2/2 and gains flying until end of turn.")],
            false,
        )
        .station_symbol(
            9,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Vigilance),
            ],
            true,
        )
}
