use crate::ids::SKILLED_ANIMATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skilled Animator: When this creature enters, target artifact you control becomes an artifact creature with base power and toughness 5/5 for as long as this creature remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKILLED_ANIMATOR,
        "Skilled Animator",
        "{2}{U}",
        &["Human", "Artificer"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            // Rule 611.2b: while this creature remains on the battlefield.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((5, 5)),
                        ..Default::default()
                    }),
                    // `ForAsLongAs` replaces the "until end of turn"
                    // duration with its own.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, target artifact you control becomes an artifact creature with base power and toughness 5/5 for as long as this creature remains on the battlefield."),
    )
}
