use crate::helpers::*;
use crate::ids::PHYREXIAN_TYRANNY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Phyrexian Tyranny: Whenever a player draws a card, that player loses 2 life unless they pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PHYREXIAN_TYRANNY, "Phyrexian Tyranny", "{U}{B}{R}").with_ability(
        Ability::triggered(
            Trigger::draws(Who::Any, None),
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
        .with_text("Whenever a player draws a card, that player loses 2 life unless they pay {2}."),
    )
}
