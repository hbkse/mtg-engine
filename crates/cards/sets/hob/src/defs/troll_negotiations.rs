use crate::helpers::*;
use crate::ids::TROLL_NEGOTIATIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Troll Negotiations: Put two +1/+1 counters on target creature you control. Then it fights target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TROLL_NEGOTIATIONS, "Troll Negotiations", "{2}{G}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()).separate_word(),
        ],
        Effect::seq(vec![
            plus_one(Objects::Target(0), 2),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
