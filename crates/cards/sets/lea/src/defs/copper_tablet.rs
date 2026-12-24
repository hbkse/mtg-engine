use crate::ids::COPPER_TABLET;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Copper Tablet: At the beginning of each player's upkeep, this artifact deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COPPER_TABLET, "Copper Tablet", "{2}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each player's upkeep, this artifact deals 1 damage to that player."),
    )
}
