use crate::helpers::*;
use crate::ids::ERA_OF_INNOVATION;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Era of Innovation: Whenever an artifact or Artificer you control enters, you may pay {1}. If you do, you get {E}{E} (two energy counters).
// Pay six {E}, Sacrifice this enchantment: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ERA_OF_INNOVATION, "Era of Innovation", "{1}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    ObjectFilter::permanent().subtype("Artificer"),
                ])),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::energy(PlayerRef::Controller, 2))),
                    otherwise: None,
                },
            )
            .with_text("Whenever an artifact or Artificer you control enters, you may pay {1}. If you do, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(6), Cost::SacrificeThis],
                vec![],
                Effect::draw(3),
            )
            .with_text("Pay six {E}, Sacrifice this enchantment: Draw three cards."),
        )
}
