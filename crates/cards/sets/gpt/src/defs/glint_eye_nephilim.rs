use crate::helpers::*;
use crate::ids::GLINT_EYE_NEPHILIM;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Glint-Eye Nephilim: Whenever this creature deals combat damage to a player, draw that many cards.
// {1}, Discard a card: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLINT_EYE_NEPHILIM,
        "Glint-Eye Nephilim",
        "{U}{B}{R}{G}",
        &["Nephilim"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, draw that many cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::DiscardCard],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{1}, Discard a card: This creature gets +1/+1 until end of turn."),
    )
}
