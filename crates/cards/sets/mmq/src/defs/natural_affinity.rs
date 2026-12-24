use crate::ids::NATURAL_AFFINITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Natural Affinity: All lands become 2/2 creatures until end of turn. They're still lands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NATURAL_AFFINITY, "Natural Affinity", "{2}{G}").spell(
        vec![],
        // Rule 611.2c: the lands on the battlefield as it resolves.
        Effect::Continuous {
            what: Objects::Matching(ObjectFilter::permanent().with_type(CardType::Land)),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((2, 2)),
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    )
}
