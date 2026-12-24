use crate::helpers::*;
use crate::ids::SARCOMANCY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sarcomancy: When this enchantment enters, create a 2/2 black Zombie creature token.
// At the beginning of your upkeep, if there are no Zombies on the battlefield, this enchantment deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SARCOMANCY, "Sarcomancy", "{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("m20", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("When this enchantment enters, create a 2/2 black Zombie creature token."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::Not(Box::new(one_exists(
                    ObjectFilter::permanent().subtype("Zombie"),
                ))),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, if there are no Zombies on the battlefield, this enchantment deals 1 damage to you."),
        )
}
