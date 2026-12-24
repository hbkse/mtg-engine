use crate::helpers::ice_age::snow_land;
use crate::helpers::*;
use crate::ids::WHITEOUT;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Whiteout: All creatures lose flying until end of turn.
// Sacrifice a snow land: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHITEOUT, "Whiteout", "{1}{G}")
        .spell(
            vec![],
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                }),
            ),
        )
        .with_ability(graveyard_ability(
            vec![Cost::SacrificeMatching(snow_land().you_control())],
            Effect::ReturnToHand(Objects::This),
            None,
            "Sacrifice a snow land: Return this card from your graveyard to your hand.",
        ))
}
