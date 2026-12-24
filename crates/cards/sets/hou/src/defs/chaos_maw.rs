use crate::ids::CHAOS_MAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chaos Maw: When this creature enters, it deals 3 damage to each other creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAOS_MAW, "Chaos Maw", "{5}{R}{R}", &["Hellion"], 6, 6).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().other()),
                amount: Amount::Fixed(3),
            },
        )
        .with_text("When this creature enters, it deals 3 damage to each other creature."),
    )
}
