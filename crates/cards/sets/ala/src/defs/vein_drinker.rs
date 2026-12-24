use crate::helpers::*;
use crate::ids::VEIN_DRINKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vein Drinker: Flying
// {R}, {T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature.
// Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let power_of = |of: Objects| Amount::Quantity {
        of,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        VEIN_DRINKER,
        "Vein Drinker",
        "{4}{B}{B}",
        &["Vampire"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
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
        .with_text("{R}, {T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."),
    )
}
