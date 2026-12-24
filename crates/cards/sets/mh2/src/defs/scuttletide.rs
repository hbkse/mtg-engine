use crate::helpers::{delirium, mana, self_static, token};
use crate::ids::SCUTTLETIDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Scuttletide: {1}, Discard a card: Create a 0/3 blue Crab creature token.
// Delirium — Crabs you control get +1/+1 as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SCUTTLETIDE, "Scuttletide", "{1}{U}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::DiscardCard],
                vec![],
                Effect::create_tokens(token("mh2", token_ids::CRAB), 1),
            )
            .with_text("{1}, Discard a card: Create a 0/3 blue Crab creature token."),
        )
        .with_ability(self_static(
            delirium(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::permanent().subtype("Crab").you_control(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
}
