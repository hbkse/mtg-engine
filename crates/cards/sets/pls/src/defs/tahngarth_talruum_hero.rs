use crate::helpers::*;
use crate::ids::TAHNGARTH_TALRUUM_HERO;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tahngarth, Talruum Hero: Vigilance
// {1}{R}, {T}: Tahngarth deals damage equal to its power to target creature. That creature deals damage equal to its power to Tahngarth.
pub fn card() -> CardDefinition {
    let power_of = |of: Objects| Amount::Quantity {
        of,
        what: Quantity::Power,
    };
    CardDefinition::creature(TAHNGARTH_TALRUUM_HERO, "Tahngarth, Talruum Hero", "{3}{R}{R}", &["Minotaur", "Warrior"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![TargetSpec::creature()],
                // Two instructions in sequence, not a fight.
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: power_of(Objects::This),
                    },
                    Effect::DealDamage {
                        from: Objects::Target(0),
                        to: DamageTo::Each(ObjectFilter::attached_self()),
                        amount: power_of(Objects::Target(0)),
                    },
                ]),
            )
            .with_text("{1}{R}, {T}: Tahngarth deals damage equal to its power to target creature. That creature deals damage equal to its power to Tahngarth."),
        )
}
