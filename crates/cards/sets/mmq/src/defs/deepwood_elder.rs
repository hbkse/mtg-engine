use crate::helpers::*;
use crate::ids::DEEPWOOD_ELDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deepwood Elder: {X}{G}{G}, {T}, Discard a card: X target lands become Forests until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPWOOD_ELDER,
        "Deepwood Elder",
        "{G}{G}",
        &["Dryad", "Spellshaper"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{G}{G}"), Cost::Tap, Cost::DiscardCard],
            // Rule 601.2c / 602.2b: exactly X targets, X announced first.
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .exactly(Amount::X),
            ],
            // Rule 305.7: they lose their other land types.
            Effect::Continuous {
                what: Objects::EachTarget,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Forest".to_string()]),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text(
            "{X}{G}{G}, {T}, Discard a card: X target lands become Forests until end of turn.",
        ),
    )
}
