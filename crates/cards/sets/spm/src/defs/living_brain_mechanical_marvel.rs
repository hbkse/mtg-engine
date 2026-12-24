use crate::ids::LIVING_BRAIN_MECHANICAL_MARVEL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Living Brain, Mechanical Marvel: At the beginning of combat on your turn, target non-Equipment artifact you control becomes an artifact creature with base power and toughness 3/3 until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_BRAIN_MECHANICAL_MARVEL,
        "Living Brain, Mechanical Marvel",
        "{4}",
        &["Robot", "Villain"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_subtype("Equipment")
                    .you_control(),
            )],
            Effect::seq(vec![
                // Rule 205.1b: "becomes an artifact creature" keeps its
                // other types and subtypes.
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                ),
                Effect::Untap(Objects::Target(0)),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target non-Equipment artifact you control becomes an artifact creature with base power and toughness 3/3 until end of turn. Untap it."),
    )
}
