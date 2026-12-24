use crate::helpers::*;
use crate::ids::AUSPICIOUS_ANCESTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Auspicious Ancestor: When this creature dies, you gain 3 life.
// Whenever a player casts a white spell, you may pay {1}. If you do, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUSPICIOUS_ANCESTOR,
        "Auspicious Ancestor",
        "{3}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::gain_life(3))
            .with_text("When this creature dies, you gain 3 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::White)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::gain_life(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever a player casts a white spell, you may pay {1}. If you do, you gain 1 life.",
        ),
    )
}
