use crate::helpers::*;
use crate::ids::BLACK_MARKET_TYCOON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Black Market Tycoon: At the beginning of your upkeep, this creature deals 2 damage to you for each Treasure you control.
// {T}: Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_MARKET_TYCOON,
        "Black Market Tycoon",
        "{R}{G}",
        &["Cat", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Scaled(
                    Box::new(count(ObjectFilter::permanent().subtype("Treasure").you_control())),
                    2,
                ),
            },
        )
        .with_text("At the beginning of your upkeep, this creature deals 2 damage to you for each Treasure you control."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
        )
        .with_text("{T}: Create a Treasure token."),
    )
}
