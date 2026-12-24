use crate::ids::VERDANT_TOUCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Verdant Touch: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Target land becomes a 2/2 creature that's still a land. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VERDANT_TOUCH, "Verdant Touch", "{1}{G}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((2, 2)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
}
