use crate::ids::WILD_MONGREL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Wild Mongrel: Discard a card: This creature gets +1/+1 and becomes the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILD_MONGREL, "Wild Mongrel", "{1}{G}", &["Dog"], 2, 2)
    // Rules 608.2d / 611.2c: the color chosen is fixed into the effect.
    .with_ability(Ability::activated(vec![Cost::DiscardCard], vec![], Effect::seq(vec![
  Effect::ChooseColor,
  Effect::pump_self(1, 1),
  Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::Characteristics(CharacteristicChanges { set_chosen_color: true, ..Default::default() })),
  ])).with_text("Discard a card: This creature gets +1/+1 and becomes the color of your choice until end of turn."))
}
