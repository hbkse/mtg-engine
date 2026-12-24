use crate::helpers::*;
use crate::ids::WILDFIRE_CERBERUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wildfire Cerberus: {5}{R}{R}: Monstrosity 1. (If this creature isn't monstrous, put a +1/+1 counter on it and it becomes monstrous.)
// When this creature becomes monstrous, it deals 2 damage to each opponent and each creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDFIRE_CERBERUS,
        "Wildfire Cerberus",
        "{4}{R}",
        &["Dog"],
        4,
        3,
    )
    .with_ability(Ability::monstrosity(1, "{5}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::EachOpponent),
                    DamageTo::Each(opponents_creatures()),
                ]),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("When this creature becomes monstrous, it deals 2 damage to each opponent and each creature they control."),
    )
}
