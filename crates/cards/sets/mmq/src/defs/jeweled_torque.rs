use crate::helpers::*;
use crate::ids::JEWELED_TORQUE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Jeweled Torque: As this artifact enters, choose a color.
// Whenever a player casts a spell of the chosen color, you may pay {2}. If you do, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JEWELED_TORQUE, "Jeweled Torque", "{2}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell().chosen_color()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::gain_life(2))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a player casts a spell of the chosen color, you may pay {2}. If you do, you gain 2 life."),
        )
}
