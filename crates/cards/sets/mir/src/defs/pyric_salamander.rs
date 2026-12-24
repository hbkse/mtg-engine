use crate::helpers::*;
use crate::ids::PYRIC_SALAMANDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Pyric Salamander: {R}: This creature gets +1/+0 until end of turn. Sacrifice this creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYRIC_SALAMANDER,
        "Pyric Salamander",
        "{1}{R}",
        &["Salamander"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                at_next_end_step(Effect::sacrifice(Objects::This)),
            ]),
        )
        .with_text("{R}: This creature gets +1/+0 until end of turn. Sacrifice this creature at the beginning of the next end step."),
    )
}
