use crate::helpers::*;
use crate::ids::SHORE_UP;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shore Up: Target creature you control gets +1/+1 and gains hexproof until end of turn. Untap it. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHORE_UP, "Shore Up", "{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            pump_and_grant(0, 1, 1, Hexproof),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
