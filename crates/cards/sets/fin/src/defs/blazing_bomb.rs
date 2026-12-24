use crate::helpers::*;
use crate::ids::BLAZING_BOMB;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Blazing Bomb: Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1 counter on this creature.
// Blow Up — {T}, Sacrifice this creature: It deals damage equal to its power to target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLAZING_BOMB, "Blazing Bomb", "{R}", &["Elemental"], 1, 1)
        .with_ability(
            Ability::triggered_if(
                Trigger::casts(Who::You, noncreature_spell()),
                Condition::AmountAtLeast {
                    amount: mana_spent_on(Objects::Triggering),
                    n: 4,
                },
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Blow Up — {T}, Sacrifice this creature: It deals damage equal to its power to target creature. Activate only as a sorcery."),
        )
}
