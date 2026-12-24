use crate::ids::FATAL_ATTRACTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fatal Attraction: Enchant creature
// When this Aura enters, it deals 2 damage to enchanted creature.
// At the beginning of your upkeep, this Aura deals 4 damage to enchanted creature.
pub fn card() -> CardDefinition {
    let hit = |n: i32| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(ObjectFilter::attached()),
        amount: Amount::Fixed(n),
    };
    CardDefinition::aura(
        FATAL_ATTRACTION,
        "Fatal Attraction",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(hit(2))
            .with_text("When this Aura enters, it deals 2 damage to enchanted creature."),
    )
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], hit(4)).with_text(
            "At the beginning of your upkeep, this Aura deals 4 damage to enchanted creature.",
        ),
    )
}
