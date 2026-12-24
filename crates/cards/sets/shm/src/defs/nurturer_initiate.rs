use crate::helpers::*;
use crate::ids::NURTURER_INITIATE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nurturer Initiate: Whenever a player casts a green spell, you may pay {1}. If you do, target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NURTURER_INITIATE,
        "Nurturer Initiate",
        "{G}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Green)),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::pump(0, 1, 1))),
                otherwise: None,
            },
        )
        .with_text("Whenever a player casts a green spell, you may pay {1}. If you do, target creature gets +1/+1 until end of turn."),
    )
}
