use crate::helpers::*;
use crate::ids::VIVIFY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Vivify: Target land becomes a 3/3 creature until end of turn. It's still a land.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIVIFY, "Vivify", "{2}{G}").spell(
        vec![target_land()],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((3, 3)),
                    ..Default::default()
                }),
            ),
            Effect::draw(1),
        ]),
    )
}
