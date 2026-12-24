use crate::helpers::*;
use crate::ids::BARROOM_BRAWL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Barroom Brawl: Target creature you control fights target creature the opponent to your left controls. Then that player may copy this spell and may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BARROOM_BRAWL, "Barroom Brawl", "{1}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            // The opponent to your left: the one opponent (rule 103.1).
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
            Effect::may_copy_this_spell(PlayerRef::EachOpponent),
        ]),
    )
}
