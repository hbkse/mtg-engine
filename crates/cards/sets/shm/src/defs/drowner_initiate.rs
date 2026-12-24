use crate::helpers::*;
use crate::ids::DROWNER_INITIATE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drowner Initiate: Whenever a player casts a blue spell, you may pay {1}. If you do, target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROWNER_INITIATE,
        "Drowner Initiate",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Blue)),
            vec![TargetSpec::player()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                })),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever a player casts a blue spell, you may pay {1}. If you do, target player mills two cards.",
        ),
    )
}
