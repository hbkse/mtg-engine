use crate::ids::SEA_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sea Serpent: This creature can't attack unless defending player controls an Island.
// When you control no Islands, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEA_SERPENT, "Sea Serpent", "{5}{U}", &["Serpent"], 5, 5)
        // Rule 508.1c.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(
                ObjectFilter::permanent().subtype("Island"),
            ),
        }))
        .with_ability(
            // Rule 603.8: a state trigger.
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent().subtype("Island").you_control(),
                        ),
                        what: Aggregate::Count,
                    },
                    n: 1,
                }))),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text("When you control no Islands, sacrifice this creature."),
        )
}
