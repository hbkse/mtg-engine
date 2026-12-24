use crate::helpers::*;
use crate::ids::MONSTROUS_RAGE;
use crate::token_ids::MONSTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Monstrous Rage: Target creature gets +2/+0 until end of turn. Create a Monster Role token attached to it. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1 and has trample.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MONSTROUS_RAGE, "Monstrous Rage", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            create_role(MONSTER, Objects::Target(0)),
        ]),
    )
}
