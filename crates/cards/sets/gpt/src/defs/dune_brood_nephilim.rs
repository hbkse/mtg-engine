use crate::helpers::*;
use crate::ids::DUNE_BROOD_NEPHILIM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dune-Brood Nephilim: Whenever this creature deals combat damage to a player, create a 1/1 colorless Sand creature token for each land you control.
pub fn card() -> CardDefinition {
    // No Scryfall token: made as the text describes it (rule 111.4).
    let sand = CardDefinition::creature_token("Sand", &[], &["Sand"], 1, 1);
    CardDefinition::creature(
        DUNE_BROOD_NEPHILIM,
        "Dune-Brood Nephilim",
        "{B}{R}{G}{W}",
        &["Nephilim"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                sand,
                count(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
            ),
        )
        .with_text("Whenever this creature deals combat damage to a player, create a 1/1 colorless Sand creature token for each land you control."),
    )
}
