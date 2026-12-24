use crate::helpers::*;
use crate::ids::SUIT_UP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Suit Up: Until end of turn, target creature or Vehicle becomes an artifact creature with base power and toughness 4/5.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUIT_UP, "Suit Up", "{2}{U}").spell(
        vec![TargetSpec::object(creature_or_vehicle())],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    // Rule 205.1b: "becomes an artifact creature" keeps its
                    // other types and subtypes.
                    add_types: vec![CardType::Artifact, CardType::Creature],
                    set_base_pt: Some((4, 5)),
                    ..Default::default()
                }),
            ),
            Effect::draw(1),
        ]),
    )
}
