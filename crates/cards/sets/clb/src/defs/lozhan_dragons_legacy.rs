use crate::helpers::*;
use crate::ids::LOZHAN_DRAGONS_LEGACY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lozhan, Dragons' Legacy: Flying
// Whenever you cast an Adventure or Dragon spell, Lozhan deals damage equal to that spell's mana value to any target that isn't a commander.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOZHAN_DRAGONS_LEGACY, "Lozhan, Dragons' Legacy", "{3}{U}{R}", &["Dragon", "Shaman"], 4, 2)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Adventure"),
                    ObjectFilter::spell().subtype("Dragon"),
                ])),
                vec![TargetSpec::any_other_target(
                    ObjectFilter::permanent().commander(),
                )],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: that_spells_mana_value(),
                },
            )
            .with_text("Whenever you cast an Adventure or Dragon spell, Lozhan deals damage equal to that spell's mana value to any target that isn't a commander."),
        )
}
