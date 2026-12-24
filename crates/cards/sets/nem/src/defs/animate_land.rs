use crate::ids::ANIMATE_LAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Animate Land: Until end of turn, target land becomes a 3/3 creature that's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANIMATE_LAND, "Animate Land", "{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((3, 3)),
                ..Default::default()
            }),
        ),
    )
}
