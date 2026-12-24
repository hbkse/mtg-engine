use crate::helpers::*;
use crate::ids::LOWLAND_OAF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lowland Oaf: {T}: Target Goblin creature you control gets +1/+0 and gains flying until end of turn. Sacrifice that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOWLAND_OAF,
        "Lowland Oaf",
        "{3}{R}",
        &["Giant", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                creatures_you_control().subtype("Goblin"),
            )],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                // Rule 603.7c: the delayed trigger follows the target.
                at_next_end_step(Effect::sacrifice(Objects::Target(0))),
            ]),
        )
        .with_text("{T}: Target Goblin creature you control gets +1/+0 and gains flying until end of turn. Sacrifice that creature at the beginning of the next end step."),
    )
}
