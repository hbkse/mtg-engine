use crate::helpers::*;
use crate::ids::ULAMOGS_DESPOILER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Ulamog's Despoiler: As this creature enters, you may put two cards your opponents own from exile into their owners' graveyards. If you do, this creature enters with four +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULAMOGS_DESPOILER,
        "Ulamog's Despoiler",
        "{6}",
        &["Eldrazi", "Processor"],
        5,
        5,
    )
    // Rules 614.12a / 614.1c: exactly two, or none.
    .with_ability(Ability::as_enters_may_choose_objects(
        opponent_card_in_exile(),
        2,
        Effect::seq(vec![
            Effect::PutIntoGraveyard(Objects::named("chosen")),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(4),
            },
        ]),
    ))
}
