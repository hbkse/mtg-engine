use crate::helpers::*;
use crate::ids::CUT_IN;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cut In: Cut In deals 4 damage to target creature.
// Create a Young Hero Role token attached to up to one target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CUT_IN, "Cut In", "{3}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(creatures_you_control())
                .optional()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::damage(4, 0),
            create_role(token_ids::YOUNG_HERO, Objects::Target(1)),
        ]),
    )
}
