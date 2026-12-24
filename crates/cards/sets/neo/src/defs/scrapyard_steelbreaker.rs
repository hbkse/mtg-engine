use crate::helpers::*;
use crate::ids::SCRAPYARD_STEELBREAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Scrapyard Steelbreaker: {1}, Sacrifice another artifact: This creature gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAPYARD_STEELBREAKER,
        "Scrapyard Steelbreaker",
        "{3}{R}",
        &["Human", "Warrior"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::pump_self(2, 1),
        )
        .with_text("{1}, Sacrifice another artifact: This creature gets +2/+1 until end of turn."),
    )
}
