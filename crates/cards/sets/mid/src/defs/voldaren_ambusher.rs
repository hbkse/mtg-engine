use crate::helpers::*;
use crate::ids::VOLDAREN_AMBUSHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voldaren Ambusher: When this creature enters, if an opponent lost life this turn, it deals X damage to up to one target creature or planeswalker, where X is the number of Vampires you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLDAREN_AMBUSHER,
        "Voldaren Ambusher",
        "{2}{R}",
        &["Vampire", "Archer"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::opponent_lost_life_this_turn(),
            vec![TargetSpec::object(creature_or_planeswalker()).optional()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Vampire").you_control()),
            },
        )
        .with_text("When this creature enters, if an opponent lost life this turn, it deals X damage to up to one target creature or planeswalker, where X is the number of Vampires you control."),
    )
}
