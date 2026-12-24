use crate::helpers::mana;
use crate::ids::FESTERLEECH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Festerleech: Whenever this creature deals combat damage to a player, you mill two cards.
// {1}{B}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FESTERLEECH,
        "Festerleech",
        "{B}",
        &["Zombie", "Leech"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you mill two cards."),
    )
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{1}{B}")], vec![], Effect::pump_self(2, 2))
            .with_text(
                "{1}{B}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
}
