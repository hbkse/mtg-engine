use crate::helpers::*;
use crate::ids::CRYSTAL_ROD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crystal Rod: Whenever a player casts a blue spell, you may pay {1}. If you do, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRYSTAL_ROD, "Crystal Rod", "{1}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Blue)),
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
            "Whenever a player casts a blue spell, you may pay {1}. If you do, you gain 1 life.",
        ),
    )
}
