use crate::helpers::*;
use crate::ids::LOTLETH_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Lotleth Giant: Undergrowth — When this creature enters, it deals 1 damage to target opponent for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOTLETH_GIANT,
        "Lotleth Giant",
        "{6}{B}",
        &["Zombie", "Giant"],
        6,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Target(0)),
                amount: undergrowth(),
            },
        )
        .with_text("Undergrowth — When this creature enters, it deals 1 damage to target opponent for each creature card in your graveyard."),
    )
}
