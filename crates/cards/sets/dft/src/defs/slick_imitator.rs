use crate::helpers::*;
use crate::ids::SLICK_IMITATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slick Imitator: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — {1}, Sacrifice this creature: Copy target spell you control. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLICK_IMITATOR, "Slick Imitator", "{1}{U}", &["Ooze"], 1, 3)
        .with_ability(Ability::start_your_engines())
        .with_ability(Ability::max_speed(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::spell().you_control())],
                Effect::copy_spell(0),
            )
            .with_text("Max speed — {1}, Sacrifice this creature: Copy target spell you control. You may choose new targets for the copy."),
        ))
}
