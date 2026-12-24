use crate::helpers::*;
use crate::ids::WANDERING_CHAMPION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wandering Champion: Whenever this creature deals combat damage to a player, if you control a blue or red permanent, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERING_CHAMPION,
        "Wandering Champion",
        "{1}{W}",
        &["Human", "Monk"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::this_deals_combat_damage_to_player(),
            Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::permanent()
                        .you_control()
                        .color(Color::Blue)
                        .color(Color::Red),
                ),
                n: 1,
            },
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, if you control a blue or red permanent, you may discard a card. If you do, draw a card."),
    )
}
