use crate::helpers::*;
use crate::ids::SAPROLING_CLUSTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Activator, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Saproling Cluster: {1}, Discard a card: Create a 1/1 green Saproling creature token. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SAPROLING_CLUSTER, "Saproling Cluster", "{1}{G}").with_ability(
        // Rule 602.1b: any player may activate it.
        Ability::activated(
            vec![mana("{1}"), Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("dom", token_ids::SAPROLING), 1),
        )
        .activated_by(Activator::AnyPlayer)
        .with_text("{1}, Discard a card: Create a 1/1 green Saproling creature token. Any player may activate this ability."),
    )
}
