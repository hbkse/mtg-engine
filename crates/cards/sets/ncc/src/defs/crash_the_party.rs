use crate::helpers::*;
use crate::ids::CRASH_THE_PARTY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crash the Party: Create a tapped 4/4 green Rhino Warrior creature token for each tapped creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRASH_THE_PARTY, "Crash the Party", "{5}{G}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("snc", token_ids::RHINO_WARRIOR),
            count(creatures_you_control().tapped(true)),
        )
        .tokens_tapped(),
    )
}
