use crate::helpers::*;
use crate::ids::VIVI_ORNITIER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;

// Vivi Ornitier: {0}: Add X mana in any combination of {U} and/or {R}, where X is Vivi Ornitier's power. Activate only during your turn and only once each turn.
// Whenever you cast a noncreature spell, put a +1/+1 counter on Vivi Ornitier and it deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIVI_ORNITIER,
        "Vivi Ornitier",
        "{1}{U}{R}",
        &["Wizard"],
        0,
        3,
    )
    .legendary()
    // Rules 106.1a / 605.3b: the colors are chosen as it's activated.
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        once_per_turn: true,
        condition: Some(Condition::YourTurn),
        ..ActivatedAbility::new(
            vec![mana("{0}")],
            vec![],
            Effect::produce(ManaProduce::any_combination_of(
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                vec![ManaType::Blue, ManaType::Red],
            )),
        )
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                damage_each_opponent(1),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, put a +1/+1 counter on Vivi Ornitier and it deals 1 damage to each opponent."),
    )
}
