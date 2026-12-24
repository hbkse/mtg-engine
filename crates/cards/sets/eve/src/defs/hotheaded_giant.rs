use crate::ids::HOTHEADED_GIANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hotheaded Giant: Haste
// This creature enters with two -1/-1 counters on it unless you've cast another red spell this turn.
pub fn card() -> CardDefinition {
    // "Another": this card is red, so when you cast it the count includes it
    // (two or more); when you didn't, one is enough. Checked as it enters.
    let red_spells = || Amount::spells_cast_this_turn(ObjectFilter::spell().color(Color::Red));
    let another_red_spell = Condition::Any(vec![
        Condition::All(vec![
            Condition::YouCastIt,
            Condition::AmountAtLeast {
                amount: red_spells(),
                n: 2,
            },
        ]),
        Condition::All(vec![
            Condition::Not(Box::new(Condition::YouCastIt)),
            Condition::AmountAtLeast {
                amount: red_spells(),
                n: 1,
            },
        ]),
    ]);
    CardDefinition::creature(
        HOTHEADED_GIANT,
        "Hotheaded Giant",
        "{3}{R}",
        &["Giant", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::Not(Box::new(another_red_spell))),
    }))
}
