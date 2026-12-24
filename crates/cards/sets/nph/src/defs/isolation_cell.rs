use crate::helpers::*;
use crate::ids::ISOLATION_CELL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Isolation Cell: Whenever an opponent casts a creature spell, that player loses 2 life unless they pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ISOLATION_CELL, "Isolation Cell", "{4}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(lose(2, PlayerRef::Triggering))),
            },
        )
        .with_text("Whenever an opponent casts a creature spell, that player loses 2 life unless they pay {2}."),
    )
}
