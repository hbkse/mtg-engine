use crate::helpers::*;
use crate::ids::TESTAMENT_OF_FAITH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Testament of Faith: {X}: This enchantment becomes an X/X Wall creature with defender in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TESTAMENT_OF_FAITH, "Testament of Faith", "{W}")
    .with_ability(Ability::activated(vec![mana("{X}")], vec![], Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Creature], add_subtypes: strings(&["Wall"]), add_abilities: vec![Ability::Keyword(Keyword::Defender)], set_base_pt_amounts: Some((Amount::X, Amount::X)), ..Default::default() }))).with_text("{X}: This enchantment becomes an X/X Wall creature with defender in addition to its other types until end of turn."))
}
