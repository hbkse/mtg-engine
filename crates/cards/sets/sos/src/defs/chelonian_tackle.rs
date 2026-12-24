use crate::helpers::*;
use crate::ids::CHELONIAN_TACKLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chelonian Tackle: Target creature you control gets +0/+10 until end of turn. Then it fights up to one target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHELONIAN_TACKLE, "Chelonian Tackle", "{2}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature())
                .optional()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::pump(0, 0, 10),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
