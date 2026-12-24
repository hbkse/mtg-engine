use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::helpers::*;
use crate::ids::RAY_OF_ERASURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ray of Erasure: Target player mills a card.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAY_OF_ERASURE, "Ray of Erasure", "{U}").spell(
        vec![TargetSpec::player()],
        then_draw_next_upkeep(Effect::Mill {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(1),
        }),
    )
}
