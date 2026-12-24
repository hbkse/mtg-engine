use crate::helpers::*;
use crate::ids::SMOLDER_INITIATE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smolder Initiate: Whenever a player casts a black spell, you may pay {1}. If you do, target player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOLDER_INITIATE,
        "Smolder Initiate",
        "{B}",
        &["Elemental", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Black)),
            vec![TargetSpec::player()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever a player casts a black spell, you may pay {1}. If you do, target player loses 1 life."),
    )
}
