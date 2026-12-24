use crate::helpers::*;
use crate::ids::KAIMA_THE_FRACTURED_CALM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mechanics::goad::GOADED;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kaima, the Fractured Calm: At the beginning of your end step, goad each creature your opponents control that's enchanted by an Aura you control. Put a +1/+1 counter on Kaima for each creature goaded this way. (Until your next turn, the goaded creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    let your_aura = ObjectFilter::permanent().subtype("Aura").you_control();
    CardDefinition::creature(
        KAIMA_THE_FRACTURED_CALM,
        "Kaima, the Fractured Calm",
        "{2}{R}{G}",
        &["Spirit"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::goad(Objects::Matching(
                    opponents_creatures().has_attached(your_aura),
                )),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::named(GOADED),
                },
            ]),
        )
        .with_text("At the beginning of your end step, goad each creature your opponents control that's enchanted by an Aura you control. Put a +1/+1 counter on Kaima for each creature goaded this way. (Until your next turn, the goaded creatures attack each combat if able and attack a player other than you if able.)"),
    )
}
