use crate::ids::SERENE_MASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Serene Master: Whenever this creature blocks, exchange its power and the power of target creature it's blocking until end of combat.
pub fn card() -> CardDefinition {
    let power = |of: Objects| Amount::Quantity {
        of,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        SERENE_MASTER,
        "Serene Master",
        "{1}{W}",
        &["Human", "Monk"],
        0,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().in_combat_with_source(),
            )],
            // Rules 701.12a, 701.12g: both must be there; each one's power
            // becomes the other's former power, as a base power (613.4b), so
            // what modifies it still applies (the ruling).
            Effect::when(
                Condition::All(vec![
                    Condition::this_on_battlefield(),
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent(),
                    },
                ]),
                Effect::seq(vec![
                    Effect::call_amount("its", power(Objects::This)),
                    Effect::call_amount("theirs", power(Objects::Target(0))),
                    Effect::UntilEndOfCombat(Box::new(Effect::seq(vec![
                        Effect::set_base_power(Objects::This, Amount::named("theirs"), true),
                        Effect::set_base_power(Objects::Target(0), Amount::named("its"), true),
                    ]))),
                ]),
            ),
        )
        .with_text("Whenever this creature blocks, exchange its power and the power of target creature it's blocking until end of combat."),
    )
}
