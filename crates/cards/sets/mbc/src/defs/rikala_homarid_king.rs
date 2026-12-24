use crate::helpers::*;
use crate::ids::RIKALA_HOMARID_KING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Rikala, Homarid King: At the beginning of your upkeep, put a tide counter on Rikala. Then if there are four or more tide counters on Rikala, remove them.
// Creatures you control get +1/+0 for each tide counter on Rikala.
// Whenever you tap an Island for mana, if there are three or more tide counters on Rikala, add an additional {U}.
pub fn card() -> CardDefinition {
    let tide = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("tide")),
    };
    let high = |n: i32| Condition::AmountAtLeast { amount: tide(), n };
    CardDefinition::creature(
        RIKALA_HOMARID_KING,
        "Rikala, Homarid King",
        "{1}{G}{U}",
        &["Lobster", "Noble"],
        0,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("tide"), 1),
                Effect::when(
                    high(4),
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: named("tide"),
                        count: tide(),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, put a tide counter on Rikala. Then if there are four or more tide counters on Rikala, remove them."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control(),
        power: tide(),
        toughness: Amount::Fixed(0),
    }))
    // Rule 605.1b: a triggered mana ability, resolving at once.
    .with_ability(
        Ability::triggered_if(
            Trigger::TappedForMana(
                ObjectFilter::permanent().subtype("Island").you_control(),
            ),
            high(3),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Blue])),
        )
        .with_text("Whenever you tap an Island for mana, if there are three or more tide counters on Rikala, add an additional {U}."),
    )
}
