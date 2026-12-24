use crate::helpers::*;
use crate::ids::INTIMIDATOR_INITIATE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Intimidator Initiate: Whenever a player casts a red spell, you may pay {1}. If you do, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTIMIDATOR_INITIATE,
        "Intimidator Initiate",
        "{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Red)),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBlock,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever a player casts a red spell, you may pay {1}. If you do, target creature can't block this turn."),
    )
}
