use crate::helpers::*;
use crate::ids::DRAGONS_DISCIPLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dragon's Disciple: As this creature enters, you may reveal a Dragon card from your hand. If you do or if you control a Dragon, this creature enters with a +1/+1 counter on it.
// Dragons you control have ward {1}. (Whenever a Dragon you control becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
pub fn card() -> CardDefinition {
    let control_dragon = || control_at_least(ObjectFilter::permanent().subtype("Dragon"), 1);
    let counter = || Effect::PutCounters {
        on: Objects::This,
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
    };
    CardDefinition::creature(
        DRAGONS_DISCIPLE,
        "Dragon's Disciple",
        "{1}{W}",
        &["Human", "Monk"],
        1,
        3,
    )
    // Rules 614.12a / 614.1c / 701.20a: one counter, for the reveal or for
    // a Dragon controlled as it enters.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(control_dragon()),
    }))
    .with_ability(Ability::as_enters_may_choose_object(
        ObjectFilter::card_in_hand().you_own().subtype("Dragon"),
        Effect::seq(vec![
            Effect::Reveal(Objects::named("chosen")),
            Effect::when(Condition::Not(Box::new(control_dragon())), counter()),
        ]),
    ))
    // Rule 702.21a.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Dragon").you_control(),
        ability: Box::new(Ability::ward("{1}", 0)),
    }))
}
