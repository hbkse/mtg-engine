use crate::helpers::*;
use crate::ids::DAWN_OF_HOPE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Dawn of Hope: Whenever you gain life, you may pay {2}. If you do, draw a card.
// {3}{W}: Create a 1/1 white Soldier creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DAWN_OF_HOPE, "Dawn of Hope", "{1}{W}")
        .with_ability(
            Ability::triggered(
                // Rule 119.9: once for each life-gaining event.
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you gain life, you may pay {2}. If you do, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{3}{W}"))],
                vec![],
                Effect::create_tokens(token("grn", token_ids::SOLDIER_1_1_WHITE_LIFELINK), 1),
            )
            .with_text("{3}{W}: Create a 1/1 white Soldier creature token with lifelink."),
        )
}
