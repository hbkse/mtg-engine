use crate::helpers::*;
use crate::ids::VENOM_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Venom Blast: Put two +1/+1 counters on target creature you control. It deals damage equal to its power to up to one other target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VENOM_BLAST, "Venom Blast", "{2}{G}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().different_from_target(0).optional(),
        ],
        Effect::seq(vec![
            plus_one(Objects::Target(0), 2),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
