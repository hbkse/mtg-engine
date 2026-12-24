use crate::helpers::*;
use crate::ids::HASTE_MAGIC;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Haste Magic: Target creature gets +3/+1 and gains haste until end of turn. Exile the top card of your library. You may play it until your next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HASTE_MAGIC, "Haste Magic", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            pump_and_grant(0, 3, 1, Keyword::Haste),
            may_play_top(1, None, PlayUntil::YourNextEndStep),
        ]),
    )
}
