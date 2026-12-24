use crate::ids::BURNING_TREE_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Burning-Tree Shaman: Whenever a player activates an ability that isn't a mana ability, this creature deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_TREE_SHAMAN,
        "Burning-Tree Shaman",
        "{1}{R}{G}",
        &["Centaur", "Shaman"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::activates_ability(Who::Any, false),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a player activates an ability that isn't a mana ability, this creature deals 1 damage to that player."),
    )
}
