use crate::ids::RUMBLING_SLUM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Rumbling Slum: At the beginning of your upkeep, this creature deals 1 damage to each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUMBLING_SLUM,
        "Rumbling Slum",
        "{1}{R}{G}{G}",
        &["Elemental"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachPlayer),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, this creature deals 1 damage to each player."),
    )
}
