use crate::helpers::*;
use crate::ids::SANCTUM_OF_CALM_WATERS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Sanctum of Calm Waters: At the beginning of your first main phase, you may draw X cards, where X is the number of Shrines you control. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SANCTUM_OF_CALM_WATERS,
        "Sanctum of Calm Waters",
        "{3}{U}",
    )
    .legendary()
    .with_subtypes(&["Shrine"])
    .with_ability(
        // Rule 505.1a: the first main phase is the precombat one.
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 608.2h: X is counted as it resolves.
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: shrines_you_control(),
                    },
                    discard(1),
                ])),
            },
        )
        .with_text("At the beginning of your first main phase, you may draw X cards, where X is the number of Shrines you control. If you do, discard a card."),
    )
}
