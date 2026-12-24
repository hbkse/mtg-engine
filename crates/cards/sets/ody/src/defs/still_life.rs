use crate::helpers::*;
use crate::ids::STILL_LIFE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Still Life: {G}{G}: This enchantment becomes a 4/3 Centaur creature in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STILL_LIFE, "Still Life", "{1}{G}{G}")
    .with_ability(Ability::activated(vec![mana("{G}{G}")], vec![], Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Creature], add_subtypes: strings(&["Centaur"]), set_base_pt: Some((4, 3)), ..Default::default() }))).with_text("{G}{G}: This enchantment becomes a 4/3 Centaur creature in addition to its other types until end of turn."))
}
