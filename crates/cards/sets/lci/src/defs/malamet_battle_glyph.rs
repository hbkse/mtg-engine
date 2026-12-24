use crate::helpers::*;
use crate::ids::MALAMET_BATTLE_GLYPH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Malamet Battle Glyph: Choose target creature you control and target creature you don't control. If the creature you control entered this turn, put a +1/+1 counter on it. Then those creatures fight each other.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MALAMET_BATTLE_GLYPH, "Malamet Battle Glyph", "{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().entered_zone_this_turn(),
                },
                plus_one_counter(Objects::Target(0)),
            ),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
