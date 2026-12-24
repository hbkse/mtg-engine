use crate::helpers::*;
use crate::ids::OTHERWORLDLY_OUTBURST;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Otherworldly Outburst: Target creature gets +1/+0 until end of turn. When that creature dies this turn, create a 3/2 colorless Eldrazi Horror creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OTHERWORLDLY_OUTBURST, "Otherworldly Outburst", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            // Rule 603.7b: a delayed trigger that lasts this turn.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::create_tokens(token("emn", token_ids::ELDRAZI_HORROR), 1),
            )
            .this_turn(),
        ]),
    )
}
