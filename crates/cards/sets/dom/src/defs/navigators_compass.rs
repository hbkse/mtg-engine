use crate::ids::NAVIGATORS_COMPASS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Navigator's Compass: When this artifact enters, you gain 3 life.
// {T}: Until end of turn, target land you control becomes the basic land type of your choice in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NAVIGATORS_COMPASS, "Navigator's Compass", "{1}")
        .with_ability(
            Ability::when_enters(Effect::gain_life(3))
                .with_text("When this artifact enters, you gain 3 life."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land).you_control(),
                )],
                // Rules 305.7 / 611.2c: the chosen type is added, fixed as
                // it resolves; the land keeps its types and abilities.
                Effect::seq(vec![
                    Effect::ChooseBasicLandType,
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_chosen_type: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("{T}: Until end of turn, target land you control becomes the basic land type of your choice in addition to its other types."),
        )
}
