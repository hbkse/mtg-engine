use crate::helpers::*;
use crate::ids::GREENER_PASTURES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Greener Pastures: At the beginning of each player's upkeep, if that player controls more lands than each other player, the player creates a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GREENER_PASTURES, "Greener Pastures", "{2}{G}")
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::Upkeep, Who::Any), active_player_controls_the_most_lands(), vec![], Effect::create_tokens_for(PlayerRef::Triggering, token("tsp", token_ids::SAPROLING), Amount::Fixed(1))).with_text("At the beginning of each player's upkeep, if that player controls more lands than each other player, the player creates a 1/1 green Saproling creature token."))
}
