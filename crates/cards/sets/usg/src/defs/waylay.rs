use crate::helpers::*;
use crate::ids::WAYLAY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Waylay: Create three 2/2 white Knight creature tokens. Exile them at the beginning of the next cleanup step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WAYLAY, "Waylay", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("fin", token_ids::KNIGHT_2_2_WHITE), 3).named("created"),
            Effect::delayed(
                DelayedAt::NextCleanup,
                Effect::exile(Objects::named("created")),
            ),
        ]),
    )
}
