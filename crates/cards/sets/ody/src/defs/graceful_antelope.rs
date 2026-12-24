use crate::helpers::*;
use crate::ids::GRACEFUL_ANTELOPE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};

// Graceful Antelope: Plainswalk (This creature can't be blocked as long as defending player controls a Plains.)
// Whenever this creature deals combat damage to a player, you may have target land become a Plains until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRACEFUL_ANTELOPE, "Graceful Antelope", "{2}{W}{W}", &["Antelope"], 1, 4)
    .with_keywords(&[Keyword::Plainswalk])
    .with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![target_land()], may(Effect::ForAsLongAs { condition: ForAsLongAs::SourceRemainsOnBattlefield, effect: Box::new(Effect::Continuous { what: Objects::Target(0), kind: land_of_type("Plains"), until_end_of_turn: true }) })).with_text("Whenever this creature deals combat damage to a player, you may have target land become a Plains until this creature leaves the battlefield."))
}
