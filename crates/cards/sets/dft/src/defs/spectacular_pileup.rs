use crate::helpers::*;
use crate::ids::SPECTACULAR_PILEUP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Spectacular Pileup: All creatures and Vehicles lose indestructible until end of turn, then destroy all creatures and Vehicles.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPECTACULAR_PILEUP, "Spectacular Pileup", "{3}{W}{W}")
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 613.1f: an ability-removing effect, applied to the
                // permanents there are now (611.2c).
                Effect::until_end_of_turn(
                    Objects::Matching(creature_or_vehicle()),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Indestructible],
                        ..Default::default()
                    }),
                ),
                Effect::Destroy(Objects::Matching(creature_or_vehicle())),
            ]),
        )
        .with_ability(Ability::cycling("{2}"))
}
