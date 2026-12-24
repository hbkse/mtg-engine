use crate::helpers::*;
use crate::ids::UNNERVING_ASSAULT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Unnerving Assault: Creatures your opponents control get -1/-0 until end of turn if {U} was spent to cast this spell, and creatures you control get +1/+0 until end of turn if {R} was spent to cast this spell. (Do both if {U}{R} was spent.)
pub fn card() -> CardDefinition {
    // Rule 601.2h: judged on resolution from all the mana spent on the spell.
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    // Only creatures on the battlefield as it resolves are affected.
    let pump = |group: ObjectFilter, power: i32| {
        Effect::seq(vec![
            Effect::call("remembered", Objects::Matching(group)),
            Effect::Pump {
                what: Objects::named("remembered"),
                power: Amount::Fixed(power),
                toughness: Amount::Fixed(0),
            },
        ])
    };
    CardDefinition::instant(UNNERVING_ASSAULT, "Unnerving Assault", "{2}{U/R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::Blue),
                pump(ObjectFilter::creature().opponent_controls(), -1),
            ),
            Effect::when(spent(ManaType::Red), pump(creatures_you_control(), 1)),
        ]),
    )
}
