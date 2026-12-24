use crate::helpers::*;
use crate::ids::DESERT_WERE_WORM;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Desert Were-Worm: This creature gets +2/+0 for each Mountain you control.
// Whenever you attack with creatures with total power 12 or greater for the first time each turn, untap all attacking creatures. After this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESERT_WERE_WORM,
        "Desert Were-Worm",
        "{4}{R}{R}",
        &["Dragon", "Wurm"],
        0,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Mountain").you_control(),
            )),
            2,
        ),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        // "For the first time each turn": the first attack that qualifies,
        // so it triggers only once each turn (rule 603.2).
        Ability::triggered_once_per_turn(
            Trigger::While {
                trigger: Box::new(Trigger::attack(Who::You, 1)),
                condition: Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature().attacking().you_control()),
                        what: Aggregate::TotalPower,
                    },
                    n: 12,
                },
            },
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(ObjectFilter::creature().attacking())),
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever you attack with creatures with total power 12 or greater for the first time each turn, untap all attacking creatures. After this phase, there is an additional combat phase."),
    )
}
