use crate::helpers::*;
use crate::ids::ANTICOGNITION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Anticognition: Counter target creature or planeswalker spell unless its controller pays {2}. If an opponent has eight or more cards in their graveyard, instead counter that spell, then scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANTICOGNITION, "Anticognition", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Planeswalker]),
        )],
        Effect::if_else(
            opponent_has_eight_in_graveyard(),
            Effect::seq(vec![Effect::counter(0), Effect::scry(2)]),
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
    )
}
