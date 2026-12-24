use crate::helpers::*;
use crate::ids::PRIZEFIGHT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Prizefight: Target creature you control fights target creature you don't control. (Each deals damage equal to its power to the other.)
// Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRIZEFIGHT, "Prizefight", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
            Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
        ]),
    )
}
