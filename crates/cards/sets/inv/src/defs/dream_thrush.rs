use crate::ids::DREAM_THRUSH;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dream Thrush: Flying
// {T}: Target land becomes the basic land type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAM_THRUSH, "Dream Thrush", "{1}{U}", &["Bird"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::seq(vec![
                    Effect::ChooseBasicLandType,
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_type: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text(
                "{T}: Target land becomes the basic land type of your choice until end of turn.",
            ),
        )
}
