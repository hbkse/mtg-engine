use crate::ids::RAVENOUS_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Ravenous Giant: At the beginning of your upkeep, this creature deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_GIANT,
        "Ravenous Giant",
        "{2}{R}{R}",
        &["Giant"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, this creature deals 1 damage to you."),
    )
}
