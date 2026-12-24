use crate::ids::FLAME_KIN_WAR_SCOUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, That};
use mtg_engine_core::target::ObjectFilter;

// Flame-Kin War Scout: When another creature enters, sacrifice this creature. If you do, this creature deals 4 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAME_KIN_WAR_SCOUT,
        "Flame-Kin War Scout",
        "{3}{R}",
        &["Elemental", "Scout"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            // Any creature, whoever controls it.
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                Effect::when(
                    Condition::YouSacrificedThisWay,
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::That(That::Triggering),
                        amount: Amount::Fixed(4),
                    },
                ),
            ]),
        )
        .with_text("When another creature enters, sacrifice this creature. If you do, this creature deals 4 damage to that creature."),
    )
}
