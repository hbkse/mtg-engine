use crate::helpers::*;
use crate::ids::PHYREXIAN_BATTLEFLIES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Phyrexian Battleflies: Flying
// {B}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.
pub fn card() -> CardDefinition {
    let Ability::Activated(mut pump) = Ability::activated(
        vec![mana("{B}")],
        vec![],
        Effect::Pump {
            what: Objects::This,
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ) else {
        unreachable!()
    };
    // Rule 602.5b: this ability's own activations this turn.
    pump.condition = Some(Condition::Not(Box::new(Condition::AmountAtLeast {
        amount: Amount::CountEvents {
            event: EventFilter::new(EventKind::AbilityActivated).with(EventPredicate::ThisAbility),
            window: Window::ThisTurn,
        },
        n: 2,
    })));
    CardDefinition::creature(
        PHYREXIAN_BATTLEFLIES,
        "Phyrexian Battleflies",
        "{B}",
        &["Phyrexian", "Insect"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Activated(pump).with_text(
        "{B}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.",
    ))
}
