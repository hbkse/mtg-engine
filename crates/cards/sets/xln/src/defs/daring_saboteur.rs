use crate::helpers::*;
use crate::ids::DARING_SABOTEUR;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};

// Daring Saboteur: {2}{U}: This creature can't be blocked this turn.
// Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARING_SABOTEUR,
        "Daring Saboteur",
        "{1}{U}",
        &["Human", "Pirate"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{2}{U}: This creature can't be blocked this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card."),
    )
}
