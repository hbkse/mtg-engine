use crate::helpers::*;
use crate::ids::GAEAS_LIEGE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, ForAsLongAs, Objects,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Gaea's Liege: As long as Gaea's Liege isn't attacking, its power and toughness are each equal to the number of Forests you control. As long as Gaea's Liege is attacking, its power and toughness are each equal to the number of Forests defending player controls.
// {T}: Target land becomes a Forest until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    // Rule 604.3: a characteristic-defining ability.
    let forests = || Amount::IfElse {
        condition: Box::new(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        }),
        then: Box::new(count(
            ObjectFilter::permanent()
                .subtype("Forest")
                .controlled_by(ControllerFilter::DefendingPlayer),
        )),
        otherwise: Box::new(count(
            ObjectFilter::permanent().subtype("Forest").you_control(),
        )),
    };
    CardDefinition::creature(
        GAEAS_LIEGE,
        "Gaea's Liege",
        "{3}{G}{G}{G}",
        &["Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: forests(),
            toughness: forests(),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Land),
            )],
            // Rule 611.2b: until the Liege leaves the battlefield. Rule
            // 305.7: the land loses its other land types.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(vec!["Forest".to_string()]),
                        ..Default::default()
                    }),
                    // `ForAsLongAs` replaces the "until end of turn"
                    // duration with its own.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{T}: Target land becomes a Forest until this creature leaves the battlefield."),
    )
}
