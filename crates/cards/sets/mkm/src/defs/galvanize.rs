use crate::helpers::*;
use crate::ids::GALVANIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Galvanize: Galvanize deals 3 damage to target creature. If you've drawn two or more cards this turn, Galvanize deals 5 damage to that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALVANIZE, "Galvanize", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            drawn_two_this_turn(),
            Effect::damage(5, 0),
            Effect::damage(3, 0),
        ),
    )
}
