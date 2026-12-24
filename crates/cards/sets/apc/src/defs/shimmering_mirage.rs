use crate::ids::SHIMMERING_MIRAGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shimmering Mirage: Target land becomes the basic land type of your choice until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHIMMERING_MIRAGE, "Shimmering Mirage", "{1}{U}").spell(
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
            Effect::draw(1),
        ]),
    )
}
