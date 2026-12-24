use crate::helpers::one_exists;
use crate::ids::TIDE_SHAPER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, ForAsLongAs, Objects,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tide Shaper: Kicker {1} (You may pay an additional {1} as you cast this spell.)
// When this creature enters, if it was kicked, target land becomes an Island for as long as this creature remains on the battlefield.
// This creature gets +1/+1 as long as an opponent controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDE_SHAPER,
        "Tide Shaper",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::kicker("{1}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            // Rule 305.7: it's an Island instead of its other land types.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_subtypes: Some(vec!["Island".to_string()]),
                        ..Default::default()
                    }),
                )),
            },
        )
        .with_text("When this creature enters, if it was kicked, target land becomes an Island for as long as this creature remains on the battlefield."),
    )
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::permanent()
                .subtype("Island")
                .opponent_controls(),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
