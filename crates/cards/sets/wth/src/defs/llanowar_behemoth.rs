use crate::ids::LLANOWAR_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Llanowar Behemoth: Tap an untapped creature you control: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_BEHEMOTH,
        "Llanowar Behemoth",
        "{3}{G}{G}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::creature().you_control(),
                1,
            )],
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text(
            "Tap an untapped creature you control: This creature gets +1/+1 until end of turn.",
        ),
    )
}
