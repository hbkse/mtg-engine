use crate::ids::ACADEMY_RAIDER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Academy Raider: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Whenever this creature deals combat damage to a player, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACADEMY_RAIDER,
        "Academy Raider",
        "{2}{R}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Intimidate])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may discard a card. If you do, draw a card."),
    )
}
