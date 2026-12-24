use crate::ids::RESCUER_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rescuer Sphinx: Flying
// As this creature enters, you may return a nonland permanent you control to its owner's hand. If you do, this creature enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESCUER_SPHINX,
        "Rescuer Sphinx",
        "{2}{U}{U}",
        &["Sphinx"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    // Rules 614.12a / 614.1c.
    .with_ability(Ability::as_enters_may_choose_object(
        ObjectFilter::permanent()
            .you_control()
            .not_type(CardType::Land),
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    ))
}
