use crate::ids::GLORYSCALE_VIASHINO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gloryscale Viashino: Whenever you cast a multicolored spell, this creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORYSCALE_VIASHINO,
        "Gloryscale Viashino",
        "{1}{R}{G}{W}",
        &["Lizard", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().multicolored()),
            vec![],
            Effect::pump_self(3, 3),
        )
        .with_text(
            "Whenever you cast a multicolored spell, this creature gets +3/+3 until end of turn.",
        ),
    )
}
