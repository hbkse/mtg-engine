use crate::ids::SHYFT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Shyft: At the beginning of your upkeep, you may have this creature become the color or colors of your choice. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHYFT,"Shyft","{4}{U}",&["Shapeshifter"],4,2)
.with_ability(
// Rule 611.2a: it lasts indefinitely.
Ability::triggered(Trigger::your_upkeep(), vec![], Effect::Optional { effect: Box::new(Effect::seq(vec![Effect::ChooseColors, Effect::Continuous { what: Objects::This, kind: ContinuousEffectKind::Characteristics(CharacteristicChanges { set_chosen_color: true, ..Default::default() }), until_end_of_turn: false }])) }).with_text("At the beginning of your upkeep, you may have this creature become the color or colors of your choice."))
}
