use crate::helpers::*;
use crate::ids::RIGHT_OF_VENGEANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Right of Vengeance: Until end of turn, whenever a creature deals combat damage to you, destroy that creature and create a 2/1 red Klingon Warrior creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIGHT_OF_VENGEANCE, "Right of Vengeance", "{3}{W}").spell(
        vec![],
        // Rules 603.7b / 603.2c: until end of turn, once for each creature
        // that deals you combat damage.
        Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::On(
                EventFilter::player_dealt_damage(Who::You, Some(true))
                    .source(ObjectFilter::creature()),
            ))),
            Effect::seq(vec![
                Effect::Destroy(Objects::Triggering),
                Effect::create_tokens(token("trc", token_ids::KLINGON_WARRIOR), 1),
            ]),
        ),
    )
}
